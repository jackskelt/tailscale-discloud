use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use axum::body::{to_bytes, Body};
use axum::http::header::HOST;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::net::UnixListener;
use tower::ServiceExt;
use tracing_subscriber::layer::SubscriberExt;

use tailscale_tunnel_manager::discloud::DiscloudState;
use tailscale_tunnel_manager::http::routes::router;
use tailscale_tunnel_manager::report::APP_LOGS;
use tailscale_tunnel_manager::templates::TemplateStore;
use tailscale_tunnel_manager::tunnels::SharedState;

fn status() -> Value {
    json!({
        "BackendState": "Running",
        "Self": { "DNSName": "panel-box.tail1.ts.net." },
        "Peer": { "nodekey:ab": { "HostName": "Ada's laptop", "DNSName": "ada-laptop.tail1.ts.net." } },
        "User": { "1": { "LoginName": "ada@example.com", "DisplayName": "Ada Example" } }
    })
}

async fn report(app: &Router) -> Value {
    let request = Request::builder()
        .uri("/api/report")
        .header(HOST, "localhost")
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

// Alone in its test binary, since the tailscaled socket comes from the environment
#[test]
fn names_stay_redacted_after_tailscaled_stops_answering() {
    let dir = std::env::temp_dir().join(format!("names-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_var("TAILSCALE_SOCKET", dir.join("tailscaled.sock"));
    std::env::set_var("TUNNELS_PATH", dir.join("tunnels.json"));
    tracing::subscriber::set_global_default(tracing_subscriber::registry().with(&APP_LOGS))
        .unwrap();

    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let failing = Arc::new(AtomicBool::new(false));
        let broken = failing.clone();
        let tailscaled = Router::new()
            .route(
                "/localapi/v0/status",
                get(move || async move {
                    if broken.load(Ordering::SeqCst) {
                        return Err(StatusCode::INTERNAL_SERVER_ERROR);
                    }
                    Ok(Json(status()))
                }),
            )
            .route("/localapi/v0/prefs", get(|| async { Json(json!({})) }));
        let listener = UnixListener::bind(dir.join("tailscaled.sock")).unwrap();
        tokio::spawn(async move { axum::serve(listener, tailscaled).await });

        let app = router(
            SharedState::default(),
            Arc::new(DiscloudState::from_env().await),
            Arc::new(TemplateStore::load(dir.join("templates.json")).await),
        );
        tracing::info!("panel-box saw ada-laptop (Ada's laptop) of Ada Example");

        for answering in [true, false] {
            failing.store(!answering, Ordering::SeqCst);
            let report = report(&app).await;

            assert_eq!(report["backend_state"].is_string(), answering);
            let logs = report["logs"]["app"].to_string();
            assert!(
                logs.contains("<redacted> saw <redacted> (<redacted>) of <redacted>"),
                "{logs}"
            );
        }
    });
    std::fs::remove_dir_all(dir).unwrap();
}
