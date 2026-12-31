use std::sync::Arc;

use axum::body::{to_bytes, Body};
use axum::http::header::{CONTENT_TYPE, HOST};
use axum::http::{Method, Request};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;

use tailscale_tunnel_manager::discloud::DiscloudState;
use tailscale_tunnel_manager::http::routes::router;
use tailscale_tunnel_manager::net::utils::bind_address;
use tailscale_tunnel_manager::storage::tunnels_json::load_tunnels;
use tailscale_tunnel_manager::templates::TemplateStore;
use tailscale_tunnel_manager::tunnels::SharedState;

async fn call(app: &Router, method: Method, uri: &str, body: Value) -> Value {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(HOST, "localhost")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert!(response.status().is_success(), "{}", response.status());
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

// Alone in its test binary, since the tunnels path comes from the environment
#[test]
fn the_service_of_a_tunnel_is_set_kept_removed_and_persisted() {
    let dir = std::env::temp_dir().join(format!("service-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_var("TUNNELS_PATH", dir.join("tunnels.json"));

    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let state = SharedState::default();
        let app = router(
            state,
            Arc::new(DiscloudState::from_env().await),
            Arc::new(TemplateStore::load(dir.join("templates.json")).await),
        );
        let port = std::net::TcpListener::bind((bind_address(), 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let tunnel = json!({
            "name": "db",
            "local_port": port,
            "target_host": "db.example",
            "target_port": 5432,
            "enabled": false,
            "service": "postgresql"
        });

        let created = call(&app, Method::POST, "/api/tunnels", tunnel).await;
        assert_eq!(created["service"], "postgresql");
        let uri = format!("/api/tunnels/{}", created["id"].as_str().unwrap());

        for (change, expected) in [
            (json!({ "name": "main" }), json!("postgresql")),
            (json!({ "service": "mysql" }), json!("mysql")),
            (json!({ "service": "" }), Value::Null),
        ] {
            call(&app, Method::PUT, &uri, change).await;

            let listed = call(&app, Method::GET, "/api/tunnels", Value::Null).await;
            assert_eq!(listed[0]["service"], expected);
            assert_eq!(
                load_tunnels().await[0].service.as_deref(),
                expected.as_str()
            );
        }
    });
    std::fs::remove_dir_all(dir).unwrap();
}
