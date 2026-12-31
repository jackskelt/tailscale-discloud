//! Optionally limits the panel to some Tailscale users and tags. Tunnels are not affected.
//!
//! In userspace networking tailnet connections arrive from the loopback address, and tailscaled
//! tells who is behind each of them through `whois`.

use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{ConnectInfo, Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::tailscale::localapi::{whois, WhoIs};

pub const ALLOWED_IDENTITIES_ENV: &str = "PANEL_ALLOWED_IDENTITIES";

/// Logins and `tag:` names that may use the panel.
#[derive(Debug, PartialEq)]
pub struct AccessList(Vec<String>);

impl AccessList {
    /// `None` leaves the panel open. A value without any entry, such as `,`, denies everyone.
    fn parse(value: &str) -> Option<Self> {
        if value.trim().is_empty() {
            return None;
        }
        let entries = value
            .split(',')
            .map(str::trim)
            .filter(|entry| !entry.is_empty())
            .map(String::from)
            .collect();
        Some(Self(entries))
    }

    pub fn entries(&self) -> &[String] {
        &self.0
    }

    // A tagged device has no personal owner, so only its tags count
    fn permits(&self, who: &WhoIs) -> bool {
        let listed = |value: &str| self.0.iter().any(|entry| entry.eq_ignore_ascii_case(value));
        match who.node.tags.as_deref() {
            Some(tags) if !tags.is_empty() => tags.iter().any(|tag| listed(tag)),
            _ => listed(&who.user_profile.login_name),
        }
    }
}

/// The restriction configured in [`ALLOWED_IDENTITIES_ENV`], if any.
pub fn access_list_from_env() -> Option<Arc<AccessList>> {
    AccessList::parse(&std::env::var(ALLOWED_IDENTITIES_ENV).unwrap_or_default()).map(Arc::new)
}

/// Reject requests from anyone not in the list, including callers that cannot be identified.
pub async fn require_allowed_identity(
    State(list): State<Arc<AccessList>>,
    request: Request,
    next: Next,
) -> Response {
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(address)| *address);
    if is_allowed(&list, peer, whois).await {
        return next.run(request).await;
    }

    (
        StatusCode::FORBIDDEN,
        "Access denied. Your Tailscale user or device tag is not in PANEL_ALLOWED_IDENTITIES.",
    )
        .into_response()
}

async fn is_allowed<F>(
    list: &AccessList,
    peer: Option<SocketAddr>,
    lookup: impl FnOnce(SocketAddr) -> F,
) -> bool
where
    F: Future<Output = Result<WhoIs, String>>,
{
    let Some(peer) = peer else {
        tracing::warn!("Denied a request without a peer address");
        return false;
    };
    let peer = SocketAddr::new(peer.ip().to_canonical(), peer.port());
    match lookup(peer).await {
        Ok(who) if list.permits(&who) => true,
        Ok(who) => {
            tracing::warn!(
                identity = ?(&who.user_profile.login_name, &who.node.tags),
                "Denied access to the panel"
            );
            false
        }
        Err(e) => {
            tracing::warn!(error = %e, "Denied a caller that could not be identified");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn list(value: &str) -> AccessList {
        AccessList::parse(value).unwrap()
    }

    fn who(login: &str, tags: Option<&[&str]>) -> WhoIs {
        serde_json::from_value(json!({
            "Node": { "Tags": tags },
            "UserProfile": { "LoginName": login }
        }))
        .unwrap()
    }

    #[test]
    fn unset_or_blank_leaves_the_panel_open() {
        assert_eq!(AccessList::parse(""), None);
        assert_eq!(AccessList::parse("  "), None);
        assert_eq!(list(" , ").entries(), [] as [&str; 0]);
    }

    #[test]
    fn matches_logins_of_people_and_tags_of_tagged_devices() {
        let allowed = list("Alice@example.com, tag:admin");
        assert!(allowed.permits(&who("alice@example.com", None)));
        assert!(allowed.permits(&who("tagged-devices", Some(&["tag:web", "tag:admin"]))));
        assert!(!allowed.permits(&who("bob@example.com", None)));
        assert!(!allowed.permits(&who("tagged-devices", Some(&["tag:web"]))));
        assert!(!allowed.permits(&who("alice@example.com", Some(&["tag:web"]))));
        assert!(!list("tagged-devices").permits(&who("tagged-devices", Some(&["tag:web"]))));
        assert!(!list(",").permits(&who("alice@example.com", None)));
    }

    #[tokio::test]
    async fn denies_whoever_cannot_be_identified() {
        let allowed = list("alice@example.com");
        let peer: SocketAddr = "[::ffff:127.0.0.1]:5000".parse().unwrap();
        let found = |address: SocketAddr| async move {
            assert_eq!(address.to_string(), "127.0.0.1:5000");
            Ok(who("alice@example.com", None))
        };

        assert!(is_allowed(&allowed, Some(peer), found).await);
        assert!(!is_allowed(&allowed, None, found).await);
        let unknown = |_| async { Err("no match".to_string()) };
        assert!(!is_allowed(&allowed, Some(peer), unknown).await);
    }
}
