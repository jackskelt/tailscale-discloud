//! Guards against DNS rebinding: a browser sends the attacker's domain in `Host`.

use std::future::Future;
use std::net::IpAddr;
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{header, uri::Authority, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::tailscale::localapi::{get_local_node_info, LocalNodeInfo};

/// Extra host names listed in `ALLOWED_HOSTS`.
pub fn allowed_hosts_from_env() -> Arc<[String]> {
    std::env::var("ALLOWED_HOSTS")
        .unwrap_or_default()
        .split(',')
        .map(|host| normalize(host.trim()))
        .filter(|host| !host.is_empty())
        .collect()
}

/// Reject requests addressed to a name that is not known to be ours.
pub async fn require_known_host(
    State(allowed): State<Arc<[String]>>,
    request: Request,
    next: Next,
) -> Response {
    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok());
    if is_allowed(host, &allowed, get_local_node_info).await {
        return next.run(request).await;
    }

    tracing::warn!(host = ?host, "Rejected request for an unknown host");
    (
        StatusCode::FORBIDDEN,
        "Host not allowed. Use the node's IP address or add this name to ALLOWED_HOSTS.",
    )
        .into_response()
}

// The node is only asked about other names, so access by IP never depends on tailscaled
async fn is_allowed<F>(host: Option<&str>, allowed: &[String], node: impl FnOnce() -> F) -> bool
where
    F: Future<Output = Result<LocalNodeInfo, String>>,
{
    let Some(authority) = host.and_then(|host| host.parse::<Authority>().ok()) else {
        return false;
    };
    let host = normalize(authority.host());
    let address = host.trim_start_matches('[').trim_end_matches(']');
    if address.parse::<IpAddr>().is_ok() || host == "localhost" || allowed.contains(&host) {
        return true;
    }

    !host.is_empty()
        && node().await.is_ok_and(|node| {
            host == normalize(&node.dns_name) || host == normalize(&node.magicdns_hostname)
        })
}

fn normalize(host: &str) -> String {
    host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node() -> LocalNodeInfo {
        LocalNodeInfo {
            magicdns_hostname: "box".into(),
            dns_name: "box.tail1234.ts.net".into(),
            ..LocalNodeInfo::default()
        }
    }

    #[tokio::test]
    async fn addresses_and_listed_names_never_ask_the_node() {
        let allowed = ["panel.internal".to_string()];
        for host in [
            "127.0.0.1:3000",
            "100.64.0.1",
            "[fd7a::1]:3000",
            "[::1]",
            "LocalHost:3000",
            "Panel.Internal.:3000",
        ] {
            let lookup = || async { panic!("asked the node about {host}") };
            assert!(is_allowed(Some(host), &allowed, lookup).await, "{host}");
        }
    }

    #[tokio::test]
    async fn accepts_only_the_names_of_the_node() {
        for (host, expected) in [
            ("box", true),
            ("BOX:3000", true),
            ("box.tail1234.ts.net.:3000", true),
            ("evil.example", false),
            ("box.evil.example", false),
            ("127.0.0.1.evil.example", false),
            ("", false),
        ] {
            let lookup = || async { Ok(node()) };
            assert_eq!(
                is_allowed(Some(host), &[], lookup).await,
                expected,
                "{host}"
            );
        }
        assert!(!is_allowed(None, &[], || async { Ok(node()) }).await);
    }

    #[tokio::test]
    async fn rejects_names_while_tailscaled_is_unavailable() {
        for node in [Err("starting".to_string()), Ok(LocalNodeInfo::default())] {
            assert!(!is_allowed(Some("box"), &[], || async { node }).await);
        }
    }
}
