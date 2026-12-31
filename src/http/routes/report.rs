use std::sync::Arc;
use std::time::Duration;

use axum::{extract::State, response::Json, routing::get, Router};
use serde::Serialize;

use crate::build_info::{build_info, BuildInfo};
use crate::discloud::DiscloudState;
use crate::http::access_guard::access_list_from_env;
use crate::http::routes::node::{read_node, ExitNodeState, NodeResponse};
use crate::report::{redact::Redactor, APP_LOGS, TAILSCALED_LOGS};
use crate::tailscale::localapi::{get_node_status, LocalApiStatus};
use crate::templates::{Template, TemplateStore};
use crate::tunnels::{SharedState, Tunnel};

/// Routes under `/api/report`.
pub fn routes(
    tunnels: SharedState,
    discloud: Arc<DiscloudState>,
    templates: Arc<TemplateStore>,
) -> Router {
    Router::new()
        .route("/api/report", get(get_report))
        .with_state((tunnels, discloud, templates))
        .route("/api/build", get(get_build))
}

async fn get_build() -> Json<BuildInfo> {
    Json(build_info().await)
}

/// Redacted data to attach to a public issue.
#[derive(Debug, Serialize)]
pub struct ReportResponse {
    pub version: &'static str,
    /// Never redacted: hashes would look like secrets.
    pub build: BuildInfo,
    /// `null`, like `exit_node`, when tailscaled could not be queried.
    pub backend_state: Option<String>,
    pub health: Vec<String>,
    pub key_expiry: Option<String>,
    pub exit_node: Option<ExitNodeState>,
    pub tunnels: TunnelCount,
    pub logs: Logs,
}

#[derive(Debug, Serialize)]
pub struct TunnelCount {
    pub total: usize,
    pub enabled: usize,
}

#[derive(Debug, Serialize)]
pub struct Logs {
    pub app: Vec<String>,
    pub tailscaled: Vec<String>,
}

fn build_report(
    build: BuildInfo,
    node: Option<NodeResponse>,
    tunnels: &[Tunnel],
    templates: &[Template],
    mut known: Vec<String>,
    logs: Logs,
) -> ReportResponse {
    for tunnel in tunnels {
        known.extend([tunnel.name.clone(), tunnel.target_host.clone()]);
    }
    known.extend(templates.iter().map(|template| template.name.clone()));
    if let Some(node) = &node {
        known.extend([
            node.node.magicdns_hostname.clone(),
            node.node.dns_name.clone(),
        ]);
    }
    let redactor = Redactor::new(&known);
    let clean = |lines: Vec<String>| -> Vec<String> {
        lines
            .iter()
            .map(|line| redactor.redact(line).replace('\n', " "))
            .collect()
    };

    let mut report = ReportResponse {
        version: env!("CARGO_PKG_VERSION"),
        build,
        backend_state: None,
        health: Vec::new(),
        key_expiry: None,
        exit_node: None,
        tunnels: TunnelCount {
            total: tunnels.len(),
            enabled: tunnels.iter().filter(|t| t.enabled).count(),
        },
        logs: Logs {
            app: clean(logs.app),
            tailscaled: clean(logs.tailscaled),
        },
    };
    if let Some(node) = node {
        report.backend_state = Some(node.backend_state);
        report.health = clean(node.health);
        report.key_expiry = node.key_expiry;
        report.exit_node = Some(node.exit_node);
    }
    report
}

/// Names of the other devices and their owners, which tailscaled logs without any marker.
fn tailnet_names(status: LocalApiStatus) -> Vec<String> {
    let mut names = Vec::new();
    for peer in status.peers.unwrap_or_default().into_values() {
        let dns_name = peer.dns_name.trim_end_matches('.');
        let label = dns_name.split('.').next().unwrap_or_default();
        names.extend([label.to_string(), dns_name.to_string(), peer.host_name]);
    }
    for user in status.users.unwrap_or_default().into_values() {
        names.extend([user.login_name, user.display_name]);
    }
    names
}

#[tracing::instrument(skip(tunnels, discloud, templates))]
async fn get_report(
    State((tunnels, discloud, templates)): State<(
        SharedState,
        Arc<DiscloudState>,
        Arc<TemplateStore>,
    )>,
) -> Json<ReportResponse> {
    tracing::debug!("GET /api/report");
    // A stuck tailscaled is one of the problems worth reporting, so it cannot hold the report
    let node = tokio::time::timeout(Duration::from_secs(5), read_node())
        .await
        .ok()
        .and_then(Result::ok);
    let status = tokio::time::timeout(Duration::from_secs(5), get_node_status())
        .await
        .ok()
        .and_then(Result::ok);

    let settings = discloud.settings().await;
    let mut known: Vec<String> = settings.app_hostnames.into_values().collect();
    known.extend(
        discloud
            .token()
            .await
            .map(|(token, _)| token.expose().to_string()),
    );
    known.extend(
        ["TAILSCALE_AUTHKEY", "DISCLOUD_TOKEN", "TAILSCALE_HOSTNAME"]
            .iter()
            .filter_map(|name| std::env::var(name).ok()),
    );
    if let Some(list) = access_list_from_env() {
        known.extend(list.entries().to_vec());
    }
    known.extend(status.map(tailnet_names).unwrap_or_default());

    let logs = Logs {
        app: APP_LOGS.lines(),
        tailscaled: TAILSCALED_LOGS.lines(),
    };
    let templates = templates.list().await;
    let tunnels = tunnels.read().await;
    let build = build_info().await;
    Json(build_report(build, node, &tunnels, &templates, known, logs))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tailscale::localapi::LocalNodeInfo;

    fn node() -> NodeResponse {
        NodeResponse {
            node: LocalNodeInfo {
                magicdns_hostname: "my-box".into(),
                ..LocalNodeInfo::default()
            },
            backend_state: "Running".into(),
            key_expiry: Some("2027-06-01T00:00:00Z".into()),
            health: vec!["my-box cannot reach 100.64.0.1".into()],
            exit_node: ExitNodeState {
                advertised: true,
                approved: false,
            },
        }
    }

    fn build() -> BuildInfo {
        BuildInfo {
            commit: "0123456789abcdef0123456789abcdef01234567-dirty",
            executable_sha256: "0123456789abcdef".repeat(4),
            public_sha256: "fedcba9876543210".repeat(4),
            target: "x86_64-unknown-linux-musl".to_string(),
        }
    }

    #[test]
    fn build_identification_is_not_redacted() {
        // Names that happen to be part of a hash or of the target must not cut into them
        let known = ["0123456789abcdef", "fedcba98", "unknown-linux"].map(String::from);
        let logs = Logs {
            app: Vec::new(),
            tailscaled: Vec::new(),
        };

        let report = build_report(build(), None, &[], &[], known.to_vec(), logs);
        let body = serde_json::to_value(report).unwrap();

        assert_eq!(body["build"], serde_json::to_value(build()).unwrap());
    }

    #[test]
    fn peers_and_their_owners_are_known_values() {
        let status = serde_json::from_value(serde_json::json!({
            "BackendState": "Running",
            "Self": {},
            "Peer": { "nodekey:ab": { "HostName": "Joao's PC", "DNSName": "joao-pc.tail1.ts.net." } },
            "User": { "1": { "LoginName": "joao@github", "DisplayName": "João Silva" } }
        }))
        .unwrap();
        let logs = Logs {
            app: Vec::new(),
            tailscaled: vec!["peer joao-pc (Joao's PC) of João Silva is idle".into()],
        };

        let report = build_report(build(), None, &[], &[], tailnet_names(status), logs);

        assert_eq!(
            report.logs.tailscaled,
            ["peer <redacted> (<redacted>) of <redacted> is idle"]
        );
    }

    #[test]
    fn template_names_are_known_values() {
        let template = Template {
            id: "id".into(),
            name: "Example Ledger".into(),
            default_port: 5432,
            icon: "database".into(),
            command: String::new(),
            url: String::new(),
        };
        let logs = Logs {
            app: vec!["opened Example Ledger".into()],
            tailscaled: Vec::new(),
        };

        let report = build_report(build(), None, &[], &[template], Vec::new(), logs);

        assert_eq!(report.logs.app, ["opened <redacted>"]);
    }

    #[test]
    fn redacts_logs_and_health_and_counts_tunnels() {
        let tunnel = Tunnel {
            id: "id".into(),
            name: "Billing".into(),
            local_port: 5432,
            target_host: "pedro042".into(),
            target_port: 5432,
            enabled: false,
            warning_id: None,
            service: None,
        };
        let logs = Logs {
            app: vec!["Billing -> pedro042:5432".into()],
            tailscaled: vec!["hello from My-Box\nat 10.0.0.1".into()],
        };

        let report = build_report(build(), Some(node()), &[tunnel], &[], Vec::new(), logs);
        let body = serde_json::to_value(report).unwrap();

        assert_eq!(
            body,
            serde_json::json!({
                "version": env!("CARGO_PKG_VERSION"),
                "build": build(),
                "backend_state": "Running",
                "health": ["<redacted> cannot reach <ip>"],
                "key_expiry": "2027-06-01T00:00:00Z",
                "exit_node": { "advertised": true, "approved": false },
                "tunnels": { "total": 1, "enabled": 0 },
                "logs": {
                    "app": ["<redacted> -> <redacted>:5432"],
                    "tailscaled": ["hello from <redacted> at <ip>"]
                }
            })
        );
    }
}
