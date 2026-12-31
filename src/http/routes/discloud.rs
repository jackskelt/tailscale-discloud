use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use axum::{
    extract::{rejection::JsonRejection, Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, put},
    Router,
};
use serde::{Deserialize, Serialize};

use crate::discloud::models::{App, Database, VscodeUser};
use crate::discloud::{DiscloudError, DiscloudState, Token, TokenSource};
use crate::http::errors::{reject, ApiErrorResponse, ApiMessage, ApiResult};

const HOSTNAME_MAX: usize = 25;
const APP_ID_MAX: usize = 64;

/// Routes under `/api/discloud`.
pub fn routes(state: Arc<DiscloudState>) -> Router {
    Router::new()
        .route("/api/discloud/status", get(get_status))
        .route("/api/discloud/token", put(set_token).delete(delete_token))
        .route("/api/discloud/panel", put(set_panel_app))
        .route("/api/discloud/apps/{id}/hostname", put(set_app_hostname))
        .route("/api/discloud/services", get(list_services))
        .with_state(state)
}

#[derive(Debug, Serialize)]
pub struct StatusResponse {
    pub connected: bool,
    pub token_source: Option<TokenSource>,
    pub username: Option<String>,
    pub plan: Option<String>,
    pub panel_app_id: Option<String>,
    pub panel_cluster: Option<String>,
    /// Why a configured token could not be used.
    pub error: Option<ApiMessage>,
}

#[derive(Deserialize)]
pub struct TokenRequest {
    token: String,
}

#[derive(Debug, Deserialize)]
pub struct PanelRequest {
    app_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct HostnameRequest {
    hostname: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ServicesQuery {
    #[serde(default)]
    refresh: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceKind {
    Database,
    App,
}

#[derive(Debug, Serialize)]
pub struct Service {
    pub kind: ServiceKind,
    pub id: String,
    pub name: String,
    pub cluster: Option<String>,
    pub same_cluster: Option<bool>,
    pub hostname: Option<String>,
    pub port: Option<u16>,
    pub engine: Option<String>,
    pub language: Option<String>,
    pub online: Option<bool>,
}

fn upstream_message(error: DiscloudError) -> ApiMessage {
    match error {
        DiscloudError::InvalidToken => ApiMessage::new("api.error.discloud_token_invalid"),
        DiscloudError::RateLimited => ApiMessage::new("api.error.discloud_rate_limited"),
        DiscloudError::Unreachable => ApiMessage::new("api.error.discloud_unreachable"),
        DiscloudError::Api(status) => {
            ApiMessage::new("api.error.discloud_api_error").param("status", status)
        }
    }
}

fn upstream_error(error: DiscloudError) -> (StatusCode, Json<ApiErrorResponse>) {
    let status = match error {
        DiscloudError::InvalidToken => StatusCode::BAD_REQUEST,
        DiscloudError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
        DiscloudError::Unreachable | DiscloudError::Api(_) => StatusCode::BAD_GATEWAY,
    };
    reject(status, upstream_message(error))
}

fn save_error(error: String) -> (StatusCode, Json<ApiErrorResponse>) {
    tracing::error!("Failed to save Discloud settings: {error}");
    reject(
        StatusCode::INTERNAL_SERVER_ERROR,
        ApiMessage::new("api.error.discloud_save_failed"),
    )
}

async fn require_token(state: &DiscloudState) -> ApiResult<Token> {
    state.token().await.map(|(token, _)| token).ok_or_else(|| {
        reject(
            StatusCode::CONFLICT,
            ApiMessage::new("api.error.discloud_not_configured"),
        )
    })
}

fn check_app_id(id: &str) -> ApiResult<()> {
    if !id.is_empty()
        && id.len() <= APP_ID_MAX
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Ok(());
    }
    Err(reject(
        StatusCode::BAD_REQUEST,
        ApiMessage::new("api.error.discloud_app_id_invalid"),
    ))
}

fn is_valid_hostname(hostname: &str) -> bool {
    hostname.len() <= HOSTNAME_MAX
        && hostname
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

async fn require_app(state: &DiscloudState, id: &str) -> ApiResult<()> {
    let token = require_token(state).await?;
    // The app may be newer than the cache, so a miss is only final on a refetch
    for refresh in [false, true] {
        let user = state
            .vscode_user(&token, refresh)
            .await
            .map_err(upstream_error)?;
        if user.apps.iter().any(|app| app.id == id) {
            return Ok(());
        }
    }
    Err(reject(
        StatusCode::NOT_FOUND,
        ApiMessage::new("api.error.discloud_app_not_found").param("id", id),
    ))
}

fn non_empty(value: Option<String>) -> Option<String> {
    value.filter(|v| !v.trim().is_empty())
}

fn cluster_of(apps: &[App], app_id: Option<&str>) -> Option<String> {
    let app = apps.iter().find(|app| Some(app.id.as_str()) == app_id)?;
    non_empty(app.cluster.clone())
}

// The API mixes cases between routes, such as "fenrir" and "BOLT"
fn same_cluster(panel: Option<&str>, other: Option<&str>) -> Option<bool> {
    Some(panel?.eq_ignore_ascii_case(other?))
}

// The id comes from upstream and goes into a request path
fn is_path_segment(id: &str) -> bool {
    id.bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Drops the databases of other accounts, unless the panel app is inside their project and so can
/// reach them.
async fn reachable_databases(
    state: &DiscloudState,
    token: &Token,
    refresh: bool,
    databases: Vec<Database>,
    user: &VscodeUser,
    panel_app_id: Option<&str>,
) -> Vec<Database> {
    let panel = cluster_of(&user.apps, panel_app_id);
    let mut projects: HashMap<String, bool> = HashMap::new();
    let mut reachable = Vec::new();

    for database in databases {
        let shared = matches!((&database.owner, &user.id), (Some(owner), Some(me)) if owner != me);
        if !shared {
            reachable.push(database);
            continue;
        }
        let cluster = database.cluster.as_deref().filter(|c| !c.trim().is_empty());
        let project = database.project.as_deref().filter(|id| is_path_segment(id));
        let (Some(app), Some(project)) = (panel_app_id, project) else {
            continue;
        };
        if same_cluster(panel.as_deref(), cluster) == Some(false) {
            continue;
        }
        let joined = match projects.get(project) {
            Some(joined) => *joined,
            None => {
                let joined = state
                    .project_apps(token, project, refresh)
                    .await
                    .inspect_err(|error| {
                        tracing::warn!(
                            ?error,
                            "Leaving out shared databases of a project that could not be read"
                        )
                    })
                    .is_ok_and(|apps| apps.iter().any(|id| id == app));
                projects.insert(project.to_string(), joined);
                joined
            }
        };
        if joined {
            reachable.push(database);
        }
    }

    reachable
}

fn build_services(
    databases: Vec<Database>,
    user: VscodeUser,
    panel_app_id: Option<&str>,
    hostnames: &BTreeMap<String, String>,
) -> Vec<Service> {
    let panel = cluster_of(&user.apps, panel_app_id);

    let databases = databases.into_iter().map(|database| {
        let cluster = non_empty(database.cluster);
        Service {
            kind: ServiceKind::Database,
            name: non_empty(database.name).unwrap_or_else(|| database.id.clone()),
            id: database.id,
            same_cluster: same_cluster(panel.as_deref(), cluster.as_deref()),
            cluster,
            hostname: non_empty(database.hostname),
            port: database.port,
            engine: database.engine,
            language: None,
            online: database.inspect.and_then(|inspect| inspect.online),
        }
    });

    let apps = user.apps.into_iter().map(|app| {
        let cluster = non_empty(app.cluster);
        Service {
            kind: ServiceKind::App,
            name: non_empty(app.name).unwrap_or_else(|| app.id.clone()),
            same_cluster: same_cluster(panel.as_deref(), cluster.as_deref()),
            cluster,
            hostname: hostnames.get(&app.id).cloned(),
            id: app.id,
            port: None,
            engine: None,
            language: app.lang,
            online: app.online,
        }
    });

    databases.chain(apps).collect()
}

#[tracing::instrument(skip(state))]
async fn get_status(State(state): State<Arc<DiscloudState>>) -> Json<StatusResponse> {
    tracing::debug!("GET /api/discloud/status");
    let panel_app_id = state.settings().await.panel_app_id;
    let mut status = StatusResponse {
        connected: false,
        token_source: None,
        username: None,
        plan: None,
        panel_app_id,
        panel_cluster: None,
        error: None,
    };

    if let Some((token, source)) = state.token().await {
        status.token_source = Some(source);
        match state.vscode_user(&token, false).await {
            Ok(user) => {
                status.connected = true;
                status.panel_cluster = cluster_of(&user.apps, status.panel_app_id.as_deref());
                status.username = user.username;
                status.plan = user.plan;
            }
            Err(e) => status.error = Some(upstream_message(e)),
        }
    }

    Json(status)
}

#[tracing::instrument(skip(state, payload))]
async fn set_token(
    State(state): State<Arc<DiscloudState>>,
    payload: Result<Json<TokenRequest>, JsonRejection>,
) -> ApiResult<StatusCode> {
    tracing::debug!("PUT /api/discloud/token");

    // The default rejection text can echo the submitted value
    let token = payload
        .ok()
        .and_then(|Json(body)| Token::parse(&body.token))
        .ok_or_else(|| upstream_error(DiscloudError::InvalidToken))?;

    let user = state
        .client
        .vscode_user(&token)
        .await
        .map_err(upstream_error)?;
    let owns = |id: &str| user.apps.iter().any(|app| app.id == id);
    state
        .update(|settings| {
            settings.token = Some(token);
            settings.panel_app_id = settings.panel_app_id.take().filter(|id| owns(id));
            settings.app_hostnames.retain(|id, _| owns(id));
        })
        .await
        .map_err(save_error)?;
    state.clear_cache();

    tracing::info!("Discloud token saved");
    Ok(StatusCode::NO_CONTENT)
}

#[tracing::instrument(skip(state))]
async fn delete_token(State(state): State<Arc<DiscloudState>>) -> ApiResult<StatusCode> {
    tracing::debug!("DELETE /api/discloud/token");
    state
        .update(|settings| settings.token = None)
        .await
        .map_err(save_error)?;
    state.clear_cache();

    tracing::info!("Saved Discloud token removed");
    Ok(StatusCode::NO_CONTENT)
}

#[tracing::instrument(skip(state))]
async fn set_panel_app(
    State(state): State<Arc<DiscloudState>>,
    Json(payload): Json<PanelRequest>,
) -> ApiResult<StatusCode> {
    tracing::debug!("PUT /api/discloud/panel");
    let app_id = non_empty(payload.app_id);

    if let Some(id) = &app_id {
        check_app_id(id)?;
        require_app(&state, id).await?;
    }

    state
        .update(|settings| settings.panel_app_id = app_id)
        .await
        .map_err(save_error)?;

    Ok(StatusCode::NO_CONTENT)
}

#[tracing::instrument(skip(state))]
async fn set_app_hostname(
    State(state): State<Arc<DiscloudState>>,
    Path(id): Path<String>,
    Json(payload): Json<HostnameRequest>,
) -> ApiResult<StatusCode> {
    tracing::debug!("PUT /api/discloud/apps/{id}/hostname");
    check_app_id(&id)?;

    let hostname = payload.hostname.unwrap_or_default().trim().to_string();
    if !is_valid_hostname(&hostname) {
        return Err(reject(
            StatusCode::BAD_REQUEST,
            ApiMessage::new("api.error.discloud_hostname_invalid").param("max", HOSTNAME_MAX),
        ));
    }

    // Removing needs no lookup, so entries of deleted apps can still be cleared
    if !hostname.is_empty() {
        require_app(&state, &id).await?;
    }

    state
        .update(|settings| {
            if hostname.is_empty() {
                settings.app_hostnames.remove(&id);
            } else {
                settings.app_hostnames.insert(id, hostname);
            }
        })
        .await
        .map_err(save_error)?;

    Ok(StatusCode::NO_CONTENT)
}

#[tracing::instrument(skip(state))]
async fn list_services(
    State(state): State<Arc<DiscloudState>>,
    Query(query): Query<ServicesQuery>,
) -> ApiResult<Json<Vec<Service>>> {
    tracing::debug!("GET /api/discloud/services");
    let token = require_token(&state).await?;

    let (databases, user) = tokio::try_join!(
        state.databases(&token, query.refresh),
        state.vscode_user(&token, query.refresh)
    )
    .map_err(upstream_error)?;

    let settings = state.settings().await;
    let databases = reachable_databases(
        &state,
        &token,
        query.refresh,
        databases,
        &user,
        settings.panel_app_id.as_deref(),
    )
    .await;
    let services = build_services(
        databases,
        user,
        settings.panel_app_id.as_deref(),
        &settings.app_hostnames,
    );
    tracing::debug!("Returning {} Discloud service(s)", services.len());

    Ok(Json(services))
}

#[cfg(test)]
mod tests;
