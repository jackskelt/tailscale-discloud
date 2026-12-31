use std::time::Instant;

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
    /// How long the panel waited for the target.
    pub duration_ms: u64,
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
    let started = Instant::now();
    let failure = match check_target_reachability(&target_host, target_port).await {
        ReachabilityResult::Reachable => None,
        ReachabilityResult::HostReachablePortClosed => Some("connection refused".to_string()),
        ReachabilityResult::HostUnreachable(reason) => Some(reason),
    };
    let duration_ms = started.elapsed().as_millis() as u64;
    let success = failure.is_none();
    let log = failure.map_or_else(
        || "Connection succeeded".to_string(),
        |reason| format!("Connection to {target_host}:{target_port} failed: {reason}"),
    );

    tracing::debug!(success = success, "Completed test connection check");

    Json(TestConnectionResponse {
        success,
        log,
        duration_ms,
    })
}

#[cfg(test)]
mod tests {
    use tokio::net::TcpListener;

    use super::*;

    async fn run(port: u16) -> TestConnectionResponse {
        test_endpoint(Json(TestConnectionRequest {
            target_host: "127.0.0.1".to_string(),
            target_port: port,
        }))
        .await
        .0
    }

    #[tokio::test]
    async fn reports_how_long_the_target_took() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();

        let open = run(port).await;
        assert!(open.success);
        assert!(open.duration_ms < 3000);

        drop(listener);
        let closed = run(port).await;
        assert!(!closed.success);
        assert!(closed.duration_ms < 3000);
    }
}
