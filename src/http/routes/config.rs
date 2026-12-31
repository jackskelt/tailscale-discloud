use axum::response::Json;

use serde::Serialize;

use crate::http::access_guard::access_list_from_env;

use crate::tailscale::localapi::{get_local_node_info, LocalNodeInfo};

/// Response for GET /api/config
#[derive(Debug, Serialize)]
pub struct ConfigResponse {
    #[serde(flatten)]
    pub node: LocalNodeInfo,
    pub version: String,
    /// Whether only some Tailscale users and tags may use the panel.
    pub access_restricted: bool,
}

#[tracing::instrument]
pub async fn get_config() -> Json<ConfigResponse> {
    tracing::debug!("GET /api/config");
    let version = env!("CARGO_PKG_VERSION").to_string();

    let node = get_local_node_info().await.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "MagicDNS unavailable");
        LocalNodeInfo::default()
    });

    tracing::debug!(
        node = ?node,
        version = %version,
        "Fetched local node configuration"
    );
    let access_restricted = access_list_from_env().is_some();
    Json(ConfigResponse {
        node,
        version,
        access_restricted,
    })
}
