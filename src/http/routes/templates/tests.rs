use std::path::PathBuf;

use axum::body::{to_bytes, Body};
use axum::http::{header::CONTENT_TYPE, Method, Request};
use serde_json::{json, Value};
use tower::ServiceExt;

use super::*;

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("templates-api-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

async fn app(path: PathBuf) -> Router {
    routes(Arc::new(TemplateStore::load(path).await))
}

async fn call(app: &Router, method: Method, uri: &str, body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

fn sample() -> Value {
    json!({
        "name": "Example DB",
        "default_port": 5432,
        "icon": "database",
        "command": "psql -h {host} -p {port} -U {user} -d {database}",
        "url": "postgresql://{user}@{host}:{port}/{database}"
    })
}

#[tokio::test]
async fn creates_updates_deletes_and_persists() {
    let dir = temp_dir();
    let path = dir.join("templates.json");
    let api = app(path.clone()).await;

    let (status, created) = call(&api, Method::POST, "/api/templates", sample()).await;
    assert_eq!(status, StatusCode::CREATED);
    let id = created["id"].as_str().unwrap().to_string();
    let mut expected = sample();
    expected["id"] = id.clone().into();
    assert_eq!(created, expected);

    let uri = format!("/api/templates/{id}");
    let renamed = json!({ "name": " Cache ", "default_port": 6379, "icon": "cache" });
    let (status, updated) = call(&api, Method::PUT, &uri, renamed).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["id"], id.as_str());
    assert_eq!(updated["name"], "Cache");
    assert_eq!(updated["command"], "");

    let reloaded = app(path.clone()).await;
    let (_, listed) = call(&reloaded, Method::GET, "/api/templates", Value::Null).await;
    assert_eq!(listed, json!([updated]));
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);

    let (status, _) = call(&api, Method::DELETE, &uri, Value::Null).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    for method in [Method::PUT, Method::DELETE] {
        let (status, body) = call(&api, method, &uri, sample()).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"]["id"], "api.error.template_not_found");
    }
    assert!(load_names(path).await.is_empty());
    std::fs::remove_dir_all(dir).unwrap();
}

async fn load_names(path: PathBuf) -> Vec<String> {
    let templates = TemplateStore::load(path).await.list().await;
    templates.into_iter().map(|t| t.name).collect()
}

#[tokio::test]
async fn rejects_invalid_fields() {
    let dir = temp_dir();
    let path = dir.join("templates.json");
    let api = app(path.clone()).await;

    for (field, value, error) in [
        ("name", json!(" "), "template_name_invalid"),
        (
            "name",
            json!("x".repeat(NAME_MAX + 1)),
            "template_name_invalid",
        ),
        ("default_port", json!(0), "template_port_range"),
        ("default_port", json!(65536), "template_port_range"),
        ("default_port", json!(-1), "template_port_range"),
        ("default_port", json!("5432"), "template_invalid"),
        ("icon", json!(""), "template_icon_invalid"),
        ("icon", json!("../db"), "template_icon_invalid"),
        ("command", json!("a\nb"), "template_command_invalid"),
        (
            "command",
            json!("x".repeat(TEXT_MAX + 1)),
            "template_command_invalid",
        ),
        (
            "url",
            json!("x".repeat(TEXT_MAX + 1)),
            "template_url_invalid",
        ),
    ] {
        let mut body = sample();
        body[field] = value;
        let (status, response) = call(&api, Method::POST, "/api/templates", body).await;

        assert_eq!(status, StatusCode::BAD_REQUEST, "{field}");
        assert_eq!(response["error"]["id"], format!("api.error.{error}"));
    }

    assert!(!path.exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn caps_the_number_of_templates() {
    let dir = temp_dir();
    let api = app(dir.join("templates.json")).await;

    for _ in 0..MAX_TEMPLATES {
        let (status, _) = call(&api, Method::POST, "/api/templates", sample()).await;
        assert_eq!(status, StatusCode::CREATED);
    }
    let (status, body) = call(&api, Method::POST, "/api/templates", sample()).await;

    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["id"], "api.error.template_limit");
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn keeps_the_list_when_it_cannot_be_saved() {
    let dir = temp_dir();
    let api = app(dir.join("missing").join("templates.json")).await;

    let (status, body) = call(&api, Method::POST, "/api/templates", sample()).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body["error"]["id"], "api.error.template_save_failed");

    let (_, listed) = call(&api, Method::GET, "/api/templates", Value::Null).await;
    assert_eq!(listed, json!([]));
    std::fs::remove_dir_all(dir).unwrap();
}
