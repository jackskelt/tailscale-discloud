use std::sync::Arc;

use axum::{
    extract::{rejection::JsonRejection, Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, put},
    Router,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::http::errors::{reject, ApiErrorResponse, ApiMessage, ApiResult};
use crate::templates::{Template, TemplateStore};

const MAX_TEMPLATES: usize = 50;
const NAME_MAX: usize = 40;
const ICON_MAX: usize = 32;
const TEXT_MAX: usize = 500;

/// Routes under `/api/templates`.
pub fn routes(store: Arc<TemplateStore>) -> Router {
    Router::new()
        .route("/api/templates", get(list_templates).post(create_template))
        .route(
            "/api/templates/{id}",
            put(update_template).delete(delete_template),
        )
        .with_state(store)
}

#[derive(Debug, Deserialize)]
struct TemplateRequest {
    name: String,
    // Wider than a port, so out of range values get the port message
    default_port: i64,
    icon: String,
    #[serde(default)]
    command: String,
    #[serde(default)]
    url: String,
}

fn invalid(message: ApiMessage) -> (StatusCode, Json<ApiErrorResponse>) {
    reject(StatusCode::BAD_REQUEST, message)
}

fn not_found(id: &str) -> (StatusCode, Json<ApiErrorResponse>) {
    reject(
        StatusCode::NOT_FOUND,
        ApiMessage::new("api.error.template_not_found").param("id", id),
    )
}

// Commands are pasted into terminals, where a line break would run them
pub(super) fn is_single_line(text: &str, max: usize) -> bool {
    text.chars().count() <= max && !text.chars().any(char::is_control)
}

fn validate(
    id: String,
    payload: Result<Json<TemplateRequest>, JsonRejection>,
) -> ApiResult<Template> {
    let Ok(Json(request)) = payload else {
        return Err(invalid(ApiMessage::new("api.error.template_invalid")));
    };

    let name = request.name.trim();
    if name.is_empty() || !is_single_line(name, NAME_MAX) {
        return Err(invalid(
            ApiMessage::new("api.error.template_name_invalid").param("max", NAME_MAX),
        ));
    }
    let default_port = u16::try_from(request.default_port)
        .ok()
        .filter(|port| *port != 0)
        .ok_or_else(|| invalid(ApiMessage::new("api.error.template_port_range")))?;
    let icon = request.icon.trim();
    let is_key = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    if icon.is_empty() || icon.len() > ICON_MAX || !icon.chars().all(is_key) {
        return Err(invalid(
            ApiMessage::new("api.error.template_icon_invalid").param("max", ICON_MAX),
        ));
    }
    let command = request.command.trim();
    if !is_single_line(command, TEXT_MAX) {
        return Err(invalid(
            ApiMessage::new("api.error.template_command_invalid").param("max", TEXT_MAX),
        ));
    }
    let url = request.url.trim();
    if !is_single_line(url, TEXT_MAX) {
        return Err(invalid(
            ApiMessage::new("api.error.template_url_invalid").param("max", TEXT_MAX),
        ));
    }

    Ok(Template {
        id,
        name: name.to_string(),
        default_port,
        icon: icon.to_string(),
        command: command.to_string(),
        url: url.to_string(),
    })
}

#[tracing::instrument(skip(store))]
async fn list_templates(State(store): State<Arc<TemplateStore>>) -> Json<Vec<Template>> {
    tracing::debug!("GET /api/templates");
    Json(store.list().await)
}

#[tracing::instrument(skip(store, payload))]
async fn create_template(
    State(store): State<Arc<TemplateStore>>,
    payload: Result<Json<TemplateRequest>, JsonRejection>,
) -> ApiResult<(StatusCode, Json<Template>)> {
    tracing::debug!("POST /api/templates");
    let template = validate(Uuid::new_v4().to_string(), payload)?;

    let created = store
        .update(|templates| {
            if templates.len() >= MAX_TEMPLATES {
                return Err(reject(
                    StatusCode::CONFLICT,
                    ApiMessage::new("api.error.template_limit").param("max", MAX_TEMPLATES),
                ));
            }
            templates.push(template.clone());
            Ok(template)
        })
        .await?;

    tracing::info!(id = %created.id, "Created template");
    Ok((StatusCode::CREATED, Json(created)))
}

#[tracing::instrument(skip(store, payload), fields(id = %id))]
async fn update_template(
    State(store): State<Arc<TemplateStore>>,
    Path(id): Path<String>,
    payload: Result<Json<TemplateRequest>, JsonRejection>,
) -> ApiResult<Json<Template>> {
    tracing::debug!("PUT /api/templates/{id}");
    let template = validate(id, payload)?;

    let updated = store
        .update(|templates| {
            let current = templates
                .iter_mut()
                .find(|t| t.id == template.id)
                .ok_or_else(|| not_found(&template.id))?;
            *current = template.clone();
            Ok(template)
        })
        .await?;

    tracing::info!(id = %updated.id, "Updated template");
    Ok(Json(updated))
}

#[tracing::instrument(skip(store), fields(id = %id))]
async fn delete_template(
    State(store): State<Arc<TemplateStore>>,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    tracing::debug!("DELETE /api/templates/{id}");

    store
        .update(|templates| {
            let index = templates
                .iter()
                .position(|t| t.id == id)
                .ok_or_else(|| not_found(&id))?;
            templates.remove(index);
            Ok(())
        })
        .await?;

    tracing::info!(%id, "Deleted template");
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests;
