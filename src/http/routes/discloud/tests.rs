use std::path::PathBuf;

use axum::body::{to_bytes, Body};
use axum::http::{header, HeaderMap, Request};
use axum::response::IntoResponse;
use serde_json::{json, Value};
use tower::ServiceExt;

use super::*;
use crate::discloud::DiscloudClient;

const GOOD: &str = "good-secret-token";

async fn serve(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

fn mock_reply(headers: &HeaderMap, body: Value) -> axum::response::Response {
    match headers.get("api-token").and_then(|v| v.to_str().ok()) {
        Some(GOOD) => Json(body).into_response(),
        Some("limited") => StatusCode::TOO_MANY_REQUESTS.into_response(),
        Some("broken") => (StatusCode::OK, "<html>").into_response(),
        Some("moved") => (StatusCode::FOUND, [(header::LOCATION, "/elsewhere")]).into_response(),
        _ => (
            StatusCode::UNAUTHORIZED,
            Json(json!({"message": "Please provide a valid token"})),
        )
            .into_response(),
    }
}

async fn mock_api() -> String {
    let app = Router::new()
        .route(
            "/vscode",
            get(|h: HeaderMap| async move {
                mock_reply(
                    &h,
                    json!({"user": {"username": "exemplo", "plan": "Safira", "appsStatus": [
                        {"id": "100", "name": "Panel", "lang": "rust", "online": true, "clusterName": "bolt"},
                        {"id": "200", "name": "Bot", "lang": "javascript", "online": false, "clusterName": "fenrir"},
                    ]}}),
                )
            }),
        )
        .route(
            "/database",
            get(|h: HeaderMap| async move {
                mock_reply(
                    &h,
                    json!({"data": [{"_id": "300db", "displayName": "Staging",
                        "dbEngine": "postgres", "vlanPort": 5432, "inspect": {"online": true},
                        "clusterName": "BOLT", "hostname": "pedro042"}]}),
                )
            }),
        );
    serve(app).await
}

struct Panel {
    app: Router,
    state: Arc<DiscloudState>,
    dir: PathBuf,
}

impl Drop for Panel {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

async fn panel_at(url: String, env_token: Option<&str>) -> Panel {
    let dir = std::env::temp_dir().join(format!("discloud-routes-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let state = Arc::new(
        DiscloudState::load(
            DiscloudClient::new(url),
            dir.join("discloud.json"),
            env_token.and_then(Token::parse),
        )
        .await,
    );
    Panel {
        app: routes(state.clone()),
        state,
        dir,
    }
}

async fn panel(env_token: Option<&str>) -> Panel {
    panel_at(mock_api().await, env_token).await
}

impl Panel {
    async fn call(&self, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(body.map_or_else(Body::empty, |b| Body::from(b.to_string())))
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        for secret in [GOOD, "bad-secret-token"] {
            assert!(!text.contains(secret), "token leaked by {method} {uri}");
        }
        let value = serde_json::from_str(&text).unwrap_or(Value::String(text));
        (status, value)
    }

    async fn status(&self) -> Value {
        self.call("GET", "/api/discloud/status", None).await.1
    }
}

#[tokio::test]
async fn saves_validated_tokens_and_falls_back_to_the_environment() {
    let panel = panel(None).await;
    assert_eq!(panel.status().await["token_source"], Value::Null);
    let (code, body) = panel.call("GET", "/api/discloud/services", None).await;
    assert_eq!(code, StatusCode::CONFLICT);
    assert_eq!(body["error"]["id"], "api.error.discloud_not_configured");

    for payload in [
        json!({"token": "bad-secret-token"}),
        json!({"token": "  "}),
        json!("bad-secret-token"),
    ] {
        let (code, body) = panel
            .call("PUT", "/api/discloud/token", Some(payload))
            .await;
        assert_eq!(code, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["id"], "api.error.discloud_token_invalid");
    }
    assert!(panel.state.token().await.is_none());

    let (code, _) = panel
        .call("PUT", "/api/discloud/token", Some(json!({"token": GOOD})))
        .await;
    assert_eq!(code, StatusCode::NO_CONTENT);
    let status = panel.status().await;
    assert_eq!(status["connected"], true);
    assert_eq!(status["token_source"], "saved");
    assert_eq!(status["username"], "exemplo");
    assert_eq!(status["plan"], "Safira");
    assert!(!format!("{:?}", panel.state.settings().await).contains(GOOD));

    let (code, _) = panel.call("DELETE", "/api/discloud/token", None).await;
    assert_eq!(code, StatusCode::NO_CONTENT);
    assert_eq!(panel.status().await["connected"], false);

    let with_env = self::panel(Some(GOOD)).await;
    with_env.call("DELETE", "/api/discloud/token", None).await;
    assert_eq!(with_env.status().await["token_source"], "env");
}

#[tokio::test]
async fn lists_services_matching_clusters_and_hostnames() {
    let panel = panel(Some(GOOD)).await;

    let (_, body) = panel.call("GET", "/api/discloud/services", None).await;
    assert!(body
        .as_array()
        .unwrap()
        .iter()
        .all(|s| s["same_cluster"].is_null()));

    let (code, body) = panel
        .call("PUT", "/api/discloud/panel", Some(json!({"app_id": "999"})))
        .await;
    assert_eq!(code, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["id"], "api.error.discloud_app_not_found");

    let (code, _) = panel
        .call("PUT", "/api/discloud/panel", Some(json!({"app_id": "100"})))
        .await;
    assert_eq!(code, StatusCode::NO_CONTENT);
    let (code, _) = panel
        .call(
            "PUT",
            "/api/discloud/apps/200/hostname",
            Some(json!({"hostname": "my_bot-1"})),
        )
        .await;
    assert_eq!(code, StatusCode::NO_CONTENT);
    assert_eq!(panel.status().await["panel_cluster"], "bolt");

    let (_, body) = panel.call("GET", "/api/discloud/services", None).await;
    assert_eq!(
        body[0],
        json!({"kind": "database", "id": "300db", "name": "Staging", "cluster": "BOLT",
            "same_cluster": true, "hostname": "pedro042", "port": 5432, "engine": "postgres",
            "language": null, "online": true})
    );
    assert_eq!(
        body[2],
        json!({"kind": "app", "id": "200", "name": "Bot", "cluster": "fenrir",
            "same_cluster": false, "hostname": "my_bot-1", "port": null, "engine": null,
            "language": "javascript", "online": false})
    );

    panel
        .call(
            "PUT",
            "/api/discloud/apps/200/hostname",
            Some(json!({"hostname": ""})),
        )
        .await;
    assert!(panel.state.settings().await.app_hostnames.is_empty());
}

#[tokio::test]
async fn a_new_token_drops_apps_the_account_does_not_have() {
    let panel = panel(None).await;
    panel
        .state
        .update(|settings| {
            settings.panel_app_id = Some("999".into());
            settings.app_hostnames = BTreeMap::from([
                ("200".into(), "kept".into()),
                ("999".into(), "dropped".into()),
            ]);
        })
        .await
        .unwrap();

    panel
        .call("PUT", "/api/discloud/token", Some(json!({"token": GOOD})))
        .await;

    let settings = panel.state.settings().await;
    assert_eq!(settings.panel_app_id, None);
    assert_eq!(
        settings.app_hostnames,
        BTreeMap::from([("200".to_string(), "kept".to_string())])
    );
}

#[tokio::test]
async fn saves_hostnames_only_for_existing_apps() {
    let panel = panel(Some(GOOD)).await;
    for id in ["999", "my-site"] {
        let (code, body) = panel
            .call(
                "PUT",
                &format!("/api/discloud/apps/{id}/hostname"),
                Some(json!({"hostname": "name"})),
            )
            .await;
        assert_eq!(code, StatusCode::NOT_FOUND, "{id}");
        assert_eq!(body["error"]["id"], "api.error.discloud_app_not_found");
    }
    assert!(panel.state.settings().await.app_hostnames.is_empty());
}

#[tokio::test]
async fn rejects_invalid_hostnames() {
    let panel = panel(None).await;
    for hostname in ["a.b", "a b", "ção", &"a".repeat(HOSTNAME_MAX + 1)] {
        let (code, body) = panel
            .call(
                "PUT",
                "/api/discloud/apps/200/hostname",
                Some(json!({"hostname": hostname})),
            )
            .await;
        assert_eq!(code, StatusCode::BAD_REQUEST, "{hostname}");
        assert_eq!(body["error"]["id"], "api.error.discloud_hostname_invalid");
    }
    assert!(is_valid_hostname(&"a".repeat(HOSTNAME_MAX)));
}

#[tokio::test]
async fn maps_upstream_failures() {
    for (token, code, id) in [
        ("wrong", 400, "api.error.discloud_token_invalid"),
        ("limited", 429, "api.error.discloud_rate_limited"),
        ("broken", 502, "api.error.discloud_api_error"),
        ("moved", 502, "api.error.discloud_api_error"),
    ] {
        let panel = panel(Some(token)).await;
        let (status, body) = panel.call("GET", "/api/discloud/services", None).await;
        assert_eq!(status.as_u16(), code, "{token}");
        assert_eq!(body["error"]["id"], id);
        assert_eq!(panel.status().await["error"]["id"], id);
    }

    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", closed.local_addr().unwrap());
    drop(closed);
    let panel = panel_at(url, Some(GOOD)).await;
    let (status, body) = panel.call("GET", "/api/discloud/services", None).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(body["error"]["id"], "api.error.discloud_unreachable");
}
