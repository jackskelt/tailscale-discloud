use std::collections::HashMap;

use axum::{http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};

use crate::http::errors::{ApiErrorResponse, ApiMessage};
use crate::tailscale::exit_node::{is_exit_node_advertised, with_exit_routes};
use crate::tailscale::localapi::{
    edit_prefs, get_node_status, get_prefs, node_info, LocalApiStatus, LocalNodeInfo, MaskedPrefs,
    Prefs,
};

#[derive(Debug, Serialize)]
pub struct NodeResponse {
    #[serde(flatten)]
    pub node: LocalNodeInfo,
    pub backend_state: String,
    /// RFC 3339 timestamp, absent when key expiry is disabled or the node is logged out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_expiry: Option<String>,
    pub health: Vec<String>,
    pub exit_node: ExitNodeState,
}

#[derive(Debug, Serialize)]
pub struct ExitNodeState {
    pub advertised: bool,
    /// Offered by this node and approved in the tailnet.
    pub approved: bool,
}

#[derive(Debug, Deserialize)]
pub struct UpdateExitNodeRequest {
    pub advertise: bool,
}

type ApiResult<T> = Result<T, (StatusCode, Json<ApiErrorResponse>)>;

/// Build a `502` response carrying the LocalAPI failure as the `detail` parameter.
fn localapi_error(id: &str, detail: String) -> (StatusCode, Json<ApiErrorResponse>) {
    tracing::warn!(error = %detail, "{id}");
    let params = HashMap::from([("detail".to_string(), detail.into())]);
    (
        StatusCode::BAD_GATEWAY,
        Json(ApiErrorResponse {
            error: ApiMessage::with_params(id, params),
        }),
    )
}

fn node_response(status: LocalApiStatus, prefs: Prefs) -> NodeResponse {
    NodeResponse {
        node: node_info(&status),
        exit_node: ExitNodeState {
            advertised: is_exit_node_advertised(&prefs.advertise_routes.unwrap_or_default()),
            approved: status.self_node.exit_node_option,
        },
        backend_state: status.backend_state,
        key_expiry: status.self_node.key_expiry,
        health: status.health.unwrap_or_default(),
    }
}

async fn read_node() -> ApiResult<NodeResponse> {
    let unavailable = |e| localapi_error("api.error.node_unavailable", e);
    let status = get_node_status().await.map_err(unavailable)?;
    let prefs = get_prefs().await.map_err(unavailable)?;
    Ok(node_response(status, prefs))
}

#[tracing::instrument]
pub async fn get_node() -> ApiResult<Json<NodeResponse>> {
    tracing::debug!("GET /api/node");
    read_node().await.map(Json)
}

#[tracing::instrument(skip(payload))]
pub async fn update_exit_node(Json(payload): Json<UpdateExitNodeRequest>) -> ApiResult<StatusCode> {
    tracing::debug!(advertise = payload.advertise, "PUT /api/node/exit-node");
    let failed = |e| localapi_error("api.error.exit_node_failed", e);

    let routes = get_prefs()
        .await
        .map_err(failed)?
        .advertise_routes
        .unwrap_or_default();
    edit_prefs(&MaskedPrefs {
        advertise_routes: with_exit_routes(routes, payload.advertise),
        advertise_routes_set: true,
    })
    .await
    .map_err(failed)?;

    tracing::info!("Exit node advertising set to {}", payload.advertise);
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn response(status: serde_json::Value, prefs: serde_json::Value) -> serde_json::Value {
        let status = serde_json::from_value(status).unwrap();
        let prefs = serde_json::from_value(prefs).unwrap();
        serde_json::to_value(node_response(status, prefs)).unwrap()
    }

    #[test]
    fn logged_out_node_has_no_addresses_or_expiry() {
        let body = response(
            json!({
                "BackendState": "NeedsLogin",
                "Self": { "DNSName": "", "TailscaleIPs": null, "ExitNodeOption": false },
                "Health": null,
                "MagicDNSSuffix": ""
            }),
            json!({ "AdvertiseRoutes": null, "AdvertiseTags": null }),
        );
        assert_eq!(
            body,
            json!({
                "magicdns_hostname": "",
                "dns_name": "",
                "ipv4": "",
                "ipv6": "",
                "backend_state": "NeedsLogin",
                "health": [],
                "exit_node": { "advertised": false, "approved": false }
            })
        );
    }

    #[test]
    fn running_exit_node() {
        let body = response(
            json!({
                "BackendState": "Running",
                "Self": {
                    "DNSName": "box.tail1234.ts.net.",
                    "TailscaleIPs": ["100.64.0.1", "fd7a::1"],
                    "KeyExpiry": "2027-06-01T00:00:00Z",
                    "ExitNodeOption": true
                },
                "Health": ["warning"],
                "MagicDNSSuffix": "tail1234.ts.net"
            }),
            json!({ "AdvertiseRoutes": ["0.0.0.0/0", "::/0"] }),
        );
        assert_eq!(
            body,
            json!({
                "magicdns_hostname": "box",
                "dns_name": "box.tail1234.ts.net",
                "ipv4": "100.64.0.1",
                "ipv6": "fd7a::1",
                "backend_state": "Running",
                "key_expiry": "2027-06-01T00:00:00Z",
                "health": ["warning"],
                "exit_node": { "advertised": true, "approved": true }
            })
        );
    }
}
