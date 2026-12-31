use axum::response::Json;

use serde::{Deserialize, Serialize};

use crate::net::reachability::{check_target_reachability, ReachabilityResult};

#[derive(Debug, Deserialize)]
pub struct TestConnectionRequest {
    pub target_host: String,
    pub target_port: u16,
}

#[derive(Debug, Serialize)]
pub struct TestConnectionResponse {
    pub success: bool,
    pub log: String,
}

#[tracing::instrument(skip(payload), fields(target_host = %payload.target_host, target_port = payload.target_port))]
pub async fn test_endpoint(
    Json(payload): Json<TestConnectionRequest>,
) -> Json<TestConnectionResponse> {
    tracing::debug!("POST /api/test");
    let TestConnectionRequest {
        target_host,
        target_port,
    } = payload;
    let failure = match check_target_reachability(&target_host, target_port).await {
        ReachabilityResult::Reachable => None,
        ReachabilityResult::HostReachablePortClosed => Some("connection refused".to_string()),
        ReachabilityResult::HostUnreachable(reason) => Some(reason),
    };
    let success = failure.is_none();
    let log = failure.map_or_else(
        || "Connection succeeded".to_string(),
        |reason| format!("Connection to {target_host}:{target_port} failed: {reason}"),
    );

    tracing::debug!(success = success, "Completed test connection check");

    Json(TestConnectionResponse { success, log })
}
