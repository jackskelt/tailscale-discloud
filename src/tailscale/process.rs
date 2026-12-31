use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use crate::tailscale::exit_node::with_exit_routes;
use crate::tailscale::localapi::endpoints::login_interactive;
use crate::tailscale::localapi::{
    get_node_status, get_prefs, start, tailscaled_socket_path, Options, Prefs,
};

/// Spawn the `tailscaled` daemon as a child process
pub async fn start_tailscaled() -> Result<tokio::process::Child, String> {
    let tailscale_state = std::env::var("TAILSCALE_STATE")
        .unwrap_or_else(|_| "/home/discloud/tailscale.state".to_string());

    tracing::debug!("Starting tailscaled child process");

    let mut cmd = Command::new("tailscaled");
    cmd.arg("--tun=userspace-networking")
        .arg(format!("--state={}", tailscale_state))
        .arg(format!("--socket={}", tailscaled_socket_path()))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to spawn tailscaled: {e}"))?;

    let stdout = child
        .stdout
        .take()
        .ok_or("Failed to open tailscaled stdout")?;
    let stderr = child
        .stderr
        .take()
        .ok_or("Failed to open tailscaled stderr")?;

    tokio::spawn(async move {
        let mut reader = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = reader.next_line().await {
            tracing::info!(target: "tailscaled", "{}", line);
        }
    });

    tokio::spawn(async move {
        let mut reader = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = reader.next_line().await {
            tracing::info!(target: "tailscaled", "{}", line);
        }
    });

    Ok(child)
}

/// Tailscale initialization flow:
/// 1. Spawn tailscaled
/// 2. Wait for the LocalAPI socket to become available
/// 3. Configure the backend via LocalAPI
/// 4. Poll status until running, requesting a login (auth key or URL) when needed
pub async fn init_tailscale_flow() -> Result<tokio::process::Child, String> {
    let tailscaled_child = start_tailscaled().await?;

    // Wait for the LocalAPI socket to become responsive
    let mut waiting_socket = false;
    let initial_status = loop {
        match get_node_status().await {
            Ok(status) => break status,
            Err(_) => {
                if !waiting_socket {
                    tracing::debug!("Waiting for tailscaled socket to be ready");
                    waiting_socket = true;
                }
            }
        }
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
    };

    let mut last_auth_url: Option<String> = initial_status.auth_url.filter(|u| !u.is_empty());

    // Query current preferences to modify and send to /localapi/v0/start
    let mut prefs = match get_prefs().await {
        Ok(p) => p,
        Err(e) => {
            tracing::warn!(
                "Failed to query current prefs from tailscaled: {}; using default prefs",
                e
            );
            Prefs::default()
        }
    };

    let hostname =
        std::env::var("TAILSCALE_HOSTNAME").unwrap_or_else(|_| "tailscale-discloud".to_string());
    let auth_key = std::env::var("TAILSCALE_AUTHKEY")
        .ok()
        .filter(|s| !s.is_empty());

    prefs.hostname = Some(hostname);
    prefs.route_all = Some(true);
    prefs.corp_dns = Some(true);
    prefs.want_running = Some(true);
    apply_advertise_env(
        &mut prefs,
        std::env::var("TAILSCALE_ADVERTISE_EXIT_NODE")
            .ok()
            .as_deref(),
        std::env::var("TAILSCALE_ADVERTISE_TAGS").ok().as_deref(),
    );

    let opts = Options {
        update_prefs: Some(prefs),
        auth_key,
    };

    tracing::debug!("Starting and configuring Tailscale via LocalAPI");
    start(opts).await?;

    let mut last_state: Option<String> = None;
    let mut login_requested = false;

    loop {
        match get_node_status().await {
            Ok(status) => {
                tracing::trace!("Tailscale status: {:#?}", &status);
                let state = status.backend_state;
                let state_changed = Some(&state) != last_state.as_ref();
                if state_changed {
                    tracing::trace!("Tailscale state transition: {:?}", state);
                    last_state = Some(state.clone());
                }

                if state == "Running" {
                    tracing::info!("Tailscale is authenticated and running.");
                    break;
                } else if state == "NeedsLogin" {
                    // /start only stores the auth key; it is this call that uses it
                    if !login_requested {
                        tracing::debug!("Requesting login...");
                        login_interactive().await?;
                        login_requested = true;
                    }
                    if let Some(auth_url) = status.auth_url {
                        if Some(&auth_url) != last_auth_url.as_ref() && !auth_url.is_empty() {
                            let clickable = crate::logging::clickable_terminal_link(&auth_url);
                            crate::logging::print_box(&[
                                "To authenticate, visit:".to_string(),
                                format!("  {clickable}"),
                            ]);
                            last_auth_url = Some(auth_url);
                        }
                    }
                } else if state == "NeedsMachineAuth" && state_changed {
                    tracing::warn!("Machine requires authorization from the Tailnet administrator.")
                }
            }
            Err(e) => {
                tracing::error!("Failed to query status: {}", e);
            }
        }
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
    }

    Ok(tailscaled_child)
}

/// Override the advertised exit node and tags, keeping the saved prefs for unset or invalid values.
fn apply_advertise_env(prefs: &mut Prefs, exit_node: Option<&str>, tags: Option<&str>) {
    match exit_node.map(str::trim) {
        None | Some("") => {}
        Some(value) => match value.parse::<bool>() {
            Ok(advertise) => {
                let routes = prefs.advertise_routes.take().unwrap_or_default();
                prefs.advertise_routes = Some(with_exit_routes(routes, advertise));
            }
            Err(_) => tracing::warn!(
                value = %value,
                "Invalid TAILSCALE_ADVERTISE_EXIT_NODE, expected true or false"
            ),
        },
    }

    let tags: Vec<String> = tags
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .map(String::from)
        .collect();
    if tags.is_empty() {
        return;
    }
    match tags.iter().find(|tag| !is_valid_tag(tag)) {
        Some(tag) => tracing::warn!(
            tag = %tag,
            "Invalid TAILSCALE_ADVERTISE_TAGS, expected tags like tag:server"
        ),
        None => prefs.advertise_tags = Some(tags),
    }
}

// Same rules as tailcfg.CheckTag upstream
fn is_valid_tag(tag: &str) -> bool {
    tag.strip_prefix("tag:").is_some_and(|name| {
        name.starts_with(|c: char| c.is_ascii_alphabetic())
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved_prefs() -> Prefs {
        Prefs {
            advertise_routes: Some(vec!["10.0.0.0/24".into()]),
            advertise_tags: Some(vec!["tag:old".into()]),
            ..Prefs::default()
        }
    }

    #[test]
    fn unset_or_invalid_env_keeps_saved_prefs() {
        for (exit_node, tags) in [
            (None, None),
            (Some(""), Some("")),
            (Some("yes"), Some("tag:ok,server")),
        ] {
            let mut prefs = saved_prefs();
            apply_advertise_env(&mut prefs, exit_node, tags);
            assert_eq!(prefs.advertise_routes, saved_prefs().advertise_routes);
            assert_eq!(prefs.advertise_tags, saved_prefs().advertise_tags);
        }
    }

    #[test]
    fn env_overrides_exit_node_and_tags() {
        let mut prefs = saved_prefs();
        apply_advertise_env(&mut prefs, Some("true"), Some(" tag:server, tag:ci-1 ,"));
        assert_eq!(
            prefs.advertise_routes.as_deref().unwrap(),
            ["10.0.0.0/24", "0.0.0.0/0", "::/0"]
        );
        assert_eq!(
            prefs.advertise_tags.as_deref().unwrap(),
            ["tag:server", "tag:ci-1"]
        );

        apply_advertise_env(&mut prefs, Some("false"), None);
        assert_eq!(prefs.advertise_routes, saved_prefs().advertise_routes);
    }

    #[test]
    fn tag_validation() {
        assert!(is_valid_tag("tag:web-2"));
        for tag in ["web", "tag:", "tag:2web", "tag:a_b", "tag:a b"] {
            assert!(!is_valid_tag(tag), "{tag}");
        }
    }
}
