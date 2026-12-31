use std::sync::Arc;

use axum::body::Body;
use axum::http::{header::HOST, Request, StatusCode};
use tower::ServiceExt;

use tailscale_tunnel_manager::discloud::{DiscloudClient, DiscloudState};
use tailscale_tunnel_manager::http::routes::router;
use tailscale_tunnel_manager::templates::TemplateStore;
use tailscale_tunnel_manager::tunnels::SharedState;

#[tokio::test]
async fn no_response_can_be_framed_or_reused_unchecked() {
    let missing = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let client = DiscloudClient::new("http://127.0.0.1:9");
    let app = router(
        SharedState::default(),
        Arc::new(DiscloudState::load(client, missing.join("discloud.json"), None).await),
        Arc::new(TemplateStore::load(missing.join("templates.json")).await),
    );

    for (host, uri, status) in [
        ("localhost", "/missing.html", StatusCode::NOT_FOUND),
        ("localhost", "/api/tunnels", StatusCode::OK),
        ("", "/", StatusCode::FORBIDDEN),
    ] {
        let request = Request::builder().uri(uri).header(HOST, host);
        let request = request.body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();

        assert_eq!(response.status(), status, "{uri}");
        assert_eq!(response.headers()["x-frame-options"], "DENY");
        assert_eq!(response.headers()["cache-control"], "no-cache");
        assert_eq!(
            response.headers()["content-security-policy"],
            "frame-ancestors 'none'"
        );
    }
}
