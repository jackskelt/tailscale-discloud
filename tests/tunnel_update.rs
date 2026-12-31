use std::sync::Arc;
use std::time::Duration;

use axum::body::{to_bytes, Body};
use axum::http::header::{CONTENT_TYPE, HOST};
use axum::http::{Method, Request};
use axum::Router;
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tower::ServiceExt;

use tailscale_tunnel_manager::discloud::DiscloudState;
use tailscale_tunnel_manager::http::routes::router;
use tailscale_tunnel_manager::net::utils::{bind_address, is_port_available};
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

/// A server that greets every connection with `name` and then echoes it.
async fn serve(name: u8) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                let _ = stream.write_all(&[name]).await;
                let (mut read, mut write) = stream.split();
                let _ = tokio::io::copy(&mut read, &mut write).await;
            });
        }
    });
    port
}

async fn read_byte(stream: &mut TcpStream) -> Option<u8> {
    let mut byte = [0; 1];
    let read = tokio::time::timeout(Duration::from_secs(5), stream.read(&mut byte)).await;
    match read.expect("nothing arrived") {
        Ok(1) => Some(byte[0]),
        _ => None,
    }
}

async fn connect(port: u16) -> (TcpStream, u8) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let name = read_byte(&mut stream).await.unwrap();
    (stream, name)
}

fn free_port() -> u16 {
    let listener = std::net::TcpListener::bind((bind_address(), 0)).unwrap();
    listener.local_addr().unwrap().port()
}

// Alone in its test binary, since the tunnels path comes from the environment
#[test]
fn updating_a_running_tunnel_restarts_it_only_when_its_route_changes() {
    let dir = std::env::temp_dir().join(format!("update-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_var("TUNNELS_PATH", dir.join("tunnels.json"));

    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let app = router(
            SharedState::default(),
            Arc::new(DiscloudState::from_env().await),
            Arc::new(TemplateStore::load(dir.join("templates.json")).await),
        );
        let (first, second) = (serve(b'1').await, serve(b'2').await);
        let port = free_port();
        let tunnel = json!({
            "name": "db",
            "local_port": port,
            "target_host": "127.0.0.1",
            "target_port": first
        });
        let created = call(&app, Method::POST, "/api/tunnels", tunnel).await;
        let uri = format!("/api/tunnels/{}", created["id"].as_str().unwrap());
        let (mut open, _) = connect(port).await;

        // The panel sends every field, changed or not
        let renamed = json!({
            "name": "main",
            "service": "postgresql",
            "local_port": port,
            "target_host": "127.0.0.1",
            "target_port": first,
            "enabled": true
        });
        call(&app, Method::PUT, &uri, renamed).await;
        open.write_all(b"x").await.unwrap();
        assert_eq!(read_byte(&mut open).await, Some(b'x'));

        call(&app, Method::PUT, &uri, json!({ "target_port": second })).await;
        assert_eq!(read_byte(&mut open).await, None);
        let (mut open, name) = connect(port).await;
        assert_eq!(name, b'2');

        let moved = free_port();
        call(&app, Method::PUT, &uri, json!({ "local_port": moved })).await;
        assert_eq!(read_byte(&mut open).await, None);
        assert!(is_port_available(port).await);
        assert_eq!(connect(moved).await.1, b'2');

        call(&app, Method::PUT, &uri, json!({ "enabled": false })).await;
        assert!(is_port_available(moved).await);
    });
    std::fs::remove_dir_all(dir).unwrap();
}
