use std::collections::HashMap;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use uuid::Uuid;

use crate::{
    http::errors::{ApiErrorResponse, ApiMessage},
    tunnels::service::TunnelSpawnError,
};

use crate::net::reachability::{check_target_reachability, ReachabilityResult};

use crate::net::utils::{is_loopback_host, is_port_available};

use crate::storage::tunnels_json::save_tunnels;
use crate::tunnels::service::{spawn_tcp_tunnel, stop_tunnel};
use crate::tunnels::{
    CreateTunnelRequest, SharedState, Tunnel, TunnelListItem, TunnelResponse, UpdateTunnelRequest,
};

// ─── Helpers ─────────────────────────────────────────────────────────────

/// Build an `ApiErrorResponse` from an i18n key with no parameters.
fn api_err(id: &str) -> ApiErrorResponse {
    ApiErrorResponse {
        error: ApiMessage::new(id),
    }
}

/// Build an `ApiErrorResponse` from an i18n key with parameters.
fn api_err_params(id: &str, params: HashMap<String, serde_json::Value>) -> ApiErrorResponse {
    ApiErrorResponse {
        error: ApiMessage::with_params(id, params),
    }
}

/// Shortcut: create a single-entry params map.
fn params1(key: &str, val: impl Into<serde_json::Value>) -> HashMap<String, serde_json::Value> {
    let mut m = HashMap::new();
    m.insert(key.to_string(), val.into());
    m
}

/// Shortcut: create a two-entry params map.
fn params2(
    k1: &str,
    v1: impl Into<serde_json::Value>,
    k2: &str,
    v2: impl Into<serde_json::Value>,
) -> HashMap<String, serde_json::Value> {
    let mut m = HashMap::new();
    m.insert(k1.to_string(), v1.into());
    m.insert(k2.to_string(), v2.into());
    m
}

// ─── Type aliases for route return types ─────────────────────────────────

type ApiResult<T> = Result<T, (StatusCode, Json<ApiErrorResponse>)>;

fn spawn_error(error: TunnelSpawnError) -> (StatusCode, Json<ApiErrorResponse>) {
    let (status, body) = match error {
        TunnelSpawnError::AddrInUse(port) => (
            StatusCode::CONFLICT,
            api_err_params("api.error.port_in_use", params1("port", port)),
        ),
        TunnelSpawnError::Other(detail) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            api_err_params("api.error.tunnel_failed", params1("detail", detail)),
        ),
    };
    (status, Json(body))
}

/// Checks on the fields of a tunnel that hold regardless of the other tunnels.
fn validate_tunnel(
    name: &str,
    local_port: u16,
    target_host: &str,
    target_port: u16,
) -> ApiResult<()> {
    // ── Validation ──────────────────────────────────────────────────────
    if name.trim().is_empty() {
        tracing::debug!("Rejected: empty name");
        return Err((
            StatusCode::BAD_REQUEST,
            Json(api_err("api.error.name_empty")),
        ));
    }

    if target_host.trim().is_empty() {
        tracing::debug!("Rejected: empty target_host");
        return Err((
            StatusCode::BAD_REQUEST,
            Json(api_err("api.error.target_host_empty")),
        ));
    }

    if local_port == 0 {
        tracing::debug!("Rejected: local_port is 0");
        return Err((
            StatusCode::BAD_REQUEST,
            Json(api_err("api.error.local_port_range")),
        ));
    }

    if target_port == 0 {
        tracing::debug!("Rejected: target_port is 0");
        return Err((
            StatusCode::BAD_REQUEST,
            Json(api_err("api.error.target_port_range")),
        ));
    }

    // ── Self-loop detection ─────────────────────────────────────────────
    if local_port == target_port && is_loopback_host(target_host) {
        tracing::debug!(
            "Rejected: self-loop (localhost:{} -> localhost:{})",
            local_port,
            target_port
        );
        return Err((
            StatusCode::BAD_REQUEST,
            Json(api_err_params(
                "api.error.self_loop",
                params1("port", local_port),
            )),
        ));
    }

    Ok(())
}

// ─── GET /api/tunnels ────────────────────────────────────────────────────

#[tracing::instrument(skip(state))]
pub async fn list_tunnels(State(state): State<SharedState>) -> Json<Vec<TunnelListItem>> {
    tracing::debug!("GET /api/tunnels");
    let tunnels = state.read().await;
    tracing::debug!("Returning {} tunnel(s)", tunnels.len());

    let items: Vec<TunnelListItem> = tunnels
        .iter()
        .map(|t| TunnelListItem { tunnel: t.clone() })
        .collect();

    Json(items)
}

// ─── POST /api/tunnels ───────────────────────────────────────────────────

#[tracing::instrument(skip(state, payload))]
pub async fn create_tunnel(
    State(state): State<SharedState>,
    Json(payload): Json<CreateTunnelRequest>,
) -> ApiResult<(StatusCode, Json<TunnelResponse>)> {
    tracing::debug!(
        name = %payload.name,
        local_port = payload.local_port,
        target_host = %payload.target_host,
        target_port = payload.target_port,
        enabled = payload.enabled,
        "POST /api/tunnels"
    );

    validate_tunnel(
        &payload.name,
        payload.local_port,
        &payload.target_host,
        payload.target_port,
    )?;

    let mut tunnels = state.write().await;

    // ── Port availability (within our state) ────────────────────────────
    if tunnels.iter().any(|t| t.local_port == payload.local_port) {
        tracing::debug!(
            "Rejected: port {} already assigned to another tunnel",
            payload.local_port
        );
        return Err((
            StatusCode::CONFLICT,
            Json(api_err_params(
                "api.error.port_assigned",
                params1("port", payload.local_port),
            )),
        ));
    }

    // ── Port availability (system-level) ────────────────────────────────
    if !is_port_available(payload.local_port).await {
        tracing::debug!(
            "Rejected: port {} is in use on the system",
            payload.local_port
        );
        return Err((
            StatusCode::CONFLICT,
            Json(api_err_params(
                "api.error.port_in_use",
                params1("port", payload.local_port),
            )),
        ));
    }

    // ── Build tunnel struct ─────────────────────────────────────────────
    let mut tunnel = Tunnel {
        id: Uuid::new_v4().to_string(),
        name: payload.name.trim().to_string(),
        local_port: payload.local_port,
        target_host: payload.target_host.trim().to_string(),
        target_port: payload.target_port,
        enabled: payload.enabled,
        warning_id: None,
    };

    let mut warning: Option<ApiMessage> = None;

    // ── Spawn tcp tunnel if enabled (with reachability pre-check) ────────────
    if tunnel.enabled {
        // Pre-flight reachability check
        match check_target_reachability(&tunnel.target_host, tunnel.target_port).await {
            ReachabilityResult::Reachable => {
                // All good — clear any stale warning.
                tunnel.warning_id = None;
            }
            ReachabilityResult::HostReachablePortClosed => {
                // Host responds but nothing on that port — warn, continue.
                tracing::debug!(
                    "{}:{} — host reachable but port closed",
                    tunnel.target_host,
                    tunnel.target_port
                );
                tunnel.warning_id = Some("api.warning.port_closed".to_string());
                warning = Some(ApiMessage::with_params(
                    "api.warning.port_closed",
                    params2(
                        "host",
                        tunnel.target_host.clone(),
                        "port",
                        tunnel.target_port,
                    ),
                ));
            }
            ReachabilityResult::HostUnreachable(reason) => {
                tracing::debug!(
                    "Rejected: host {} unreachable — {reason}",
                    tunnel.target_host
                );
                return Err((
                    StatusCode::BAD_GATEWAY,
                    Json(api_err_params(
                        "api.error.host_unreachable",
                        params2("host", tunnel.target_host.clone(), "reason", reason),
                    )),
                ));
            }
        }

        spawn_tcp_tunnel(tunnel.local_port, &tunnel.target_host, tunnel.target_port)
            .await
            .map_err(|e| {
                tracing::error!("tcp tunnel failed for '{}': {e}", tunnel.name);
                spawn_error(e)
            })?;
    }

    tunnels.push(tunnel.clone());

    // ── Persist ─────────────────────────────────────────────────────────
    if let Err(e) = save_tunnels(&tunnels).await {
        tracing::error!("Persistence failed (tunnel IS running): {e}");
    }

    tracing::info!("Created tunnel '{}' id={}", tunnel.name, tunnel.id);

    let response = TunnelResponse { tunnel, warning };

    Ok((StatusCode::CREATED, Json(response)))
}

// ─── PUT /api/tunnels/:id ────────────────────────────────────────────────

#[tracing::instrument(skip(state, payload), fields(
    id = %id,
))]
pub async fn update_tunnel(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateTunnelRequest>,
) -> ApiResult<Json<TunnelResponse>> {
    tracing::debug!(
        id = %id,
        name = ?payload.name,
        local_port = ?payload.local_port,
        target_host = ?payload.target_host,
        target_port = ?payload.target_port,
        enabled = ?payload.enabled,
        "PUT /api/tunnels/{id}"
    );

    let mut tunnels = state.write().await;

    let index = tunnels.iter().position(|t| t.id == id).ok_or_else(|| {
        tracing::debug!("Not found");
        (
            StatusCode::NOT_FOUND,
            Json(api_err_params(
                "api.error.tunnel_not_found",
                params1("id", id.clone()),
            )),
        )
    })?;

    let tunnel = &tunnels[index];

    // ── Compute new values ──────────────────────────────────────────────
    let new_name = payload
        .name
        .as_deref()
        .map(|n| n.trim().to_string())
        .unwrap_or_else(|| tunnel.name.clone());
    let new_local_port = payload.local_port.unwrap_or(tunnel.local_port);
    let new_target_host = payload
        .target_host
        .as_deref()
        .map(|h| h.trim().to_string())
        .unwrap_or_else(|| tunnel.target_host.clone());
    let new_target_port = payload.target_port.unwrap_or(tunnel.target_port);
    let new_enabled = payload.enabled.unwrap_or(tunnel.enabled);

    validate_tunnel(&new_name, new_local_port, &new_target_host, new_target_port)?;

    // ── Port validation if changed ──────────────────────────────────────
    if new_local_port != tunnel.local_port {
        if tunnels
            .iter()
            .enumerate()
            .any(|(i, t)| i != index && t.local_port == new_local_port)
        {
            tracing::debug!("Port {} already assigned to another tunnel", new_local_port);
            return Err((
                StatusCode::CONFLICT,
                Json(api_err_params(
                    "api.error.port_assigned",
                    params1("port", new_local_port),
                )),
            ));
        }

        if !is_port_available(new_local_port).await {
            tracing::debug!("Port {} in use on the system", new_local_port);
            return Err((
                StatusCode::CONFLICT,
                Json(api_err_params(
                    "api.error.port_in_use",
                    params1("port", new_local_port),
                )),
            ));
        }
    }

    // Determine whether the tunnel is transitioning to enabled or the
    // target changed while enabled — in either case we need a
    // reachability check.
    let was_enabled = tunnel.enabled;
    let target_changed =
        new_target_host != tunnel.target_host || new_target_port != tunnel.target_port;
    let needs_reachability_check =
        new_enabled && (!was_enabled || target_changed || new_local_port != tunnel.local_port);

    let mut warning: Option<ApiMessage> = None;

    // Track the warning key to persist on the tunnel struct.
    let mut warning_key: Option<String> = None;

    if needs_reachability_check {
        match check_target_reachability(&new_target_host, new_target_port).await {
            ReachabilityResult::Reachable => {
                // Clear any previous warning.
                warning_key = None;
            }
            ReachabilityResult::HostReachablePortClosed => {
                tracing::debug!(
                    "{new_target_host}:{new_target_port} — host reachable but port closed"
                );
                warning_key = Some("api.warning.port_closed".to_string());
                warning = Some(ApiMessage::with_params(
                    "api.warning.port_closed",
                    params2("host", new_target_host.clone(), "port", new_target_port),
                ));
            }
            ReachabilityResult::HostUnreachable(reason) => {
                tracing::debug!("Rejected: host {new_target_host} unreachable — {reason}");
                return Err((
                    StatusCode::BAD_GATEWAY,
                    Json(api_err_params(
                        "api.error.host_unreachable",
                        params2("host", new_target_host.clone(), "reason", reason),
                    )),
                ));
            }
        }
    }

    // ── Replace the running tunnel ───────────────────────────────────────
    let old_target = (
        tunnel.local_port,
        tunnel.target_host.clone(),
        tunnel.target_port,
    );
    if was_enabled {
        stop_tunnel(old_target.0).await;
    }

    if new_enabled {
        if let Err(e) = spawn_tcp_tunnel(new_local_port, &new_target_host, new_target_port).await {
            tracing::error!("tunnel failed: {e}");
            if was_enabled {
                let (port, host, target_port) = &old_target;
                if let Err(e) = spawn_tcp_tunnel(*port, host, *target_port).await {
                    tracing::error!("Failed to restore the previous tunnel: {e}");
                }
            }
            return Err(spawn_error(e));
        }
    }

    // ── Apply changes ───────────────────────────────────────────────────
    let tunnel = &mut tunnels[index];
    tunnel.name = new_name;
    tunnel.local_port = new_local_port;
    tunnel.target_host = new_target_host;
    tunnel.target_port = new_target_port;
    tunnel.enabled = new_enabled;
    // Persist the warning on the tunnel (or clear it).
    if needs_reachability_check {
        tunnel.warning_id = warning_key;
    } else if !new_enabled {
        // Disabled tunnels should not carry stale warnings.
        tunnel.warning_id = None;
    }

    let updated = tunnel.clone();

    // ── Persist ─────────────────────────────────────────────────────────
    if let Err(e) = save_tunnels(&tunnels).await {
        tracing::error!("Persistence failed (tunnel IS running): {e}");
    }

    tracing::info!(
        "Updated tunnel '{}' enabled={}",
        updated.name,
        updated.enabled
    );

    let response = TunnelResponse {
        tunnel: updated,
        warning,
    };

    Ok(Json(response))
}

// ─── DELETE /api/tunnels/:id ─────────────────────────────────────────────

#[tracing::instrument(skip(state), fields(id = %id))]
pub async fn delete_tunnel(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    tracing::debug!(id = %id, "DELETE /api/tunnels/{id}");

    let mut tunnels = state.write().await;

    let index = tunnels.iter().position(|t| t.id == id).ok_or_else(|| {
        tracing::debug!("Not found");
        (
            StatusCode::NOT_FOUND,
            Json(api_err_params(
                "api.error.tunnel_not_found",
                params1("id", id.clone()),
            )),
        )
    })?;

    let tunnel = &tunnels[index];
    let name = tunnel.name.clone();

    // ── Stop tunnel ──────────────────────────────────────────────────────
    if tunnel.enabled {
        stop_tunnel(tunnel.local_port).await;
    }

    tunnels.remove(index);

    // ── Persist ─────────────────────────────────────────────────────────
    if let Err(e) = save_tunnels(&tunnels).await {
        tracing::error!("Persistence failed: {e}");
    }

    tracing::info!("Deleted tunnel '{}' id={}", name, id);

    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use tokio::sync::RwLock;

    use super::*;
    use crate::net::utils::bind_address;

    #[tokio::test]
    async fn a_port_taken_by_a_tunnel_is_reported_as_assigned() {
        let listener = tokio::net::TcpListener::bind((bind_address(), 0))
            .await
            .unwrap();
        let port = listener.local_addr().unwrap().port();
        let state: SharedState = Arc::new(RwLock::new(vec![Tunnel {
            id: "id".into(),
            name: "db".into(),
            local_port: port,
            target_host: "postgres".into(),
            target_port: 5432,
            enabled: true,
            warning_id: None,
        }]));

        let (status, body) = create_tunnel(
            State(state),
            Json(CreateTunnelRequest {
                name: "other".into(),
                local_port: port,
                target_host: "postgres".into(),
                target_port: 5432,
                enabled: true,
            }),
        )
        .await
        .unwrap_err();

        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body.0.error.id, "api.error.port_assigned");
    }

    #[tokio::test]
    async fn an_update_is_validated_like_a_new_tunnel() {
        let tunnel = Tunnel {
            id: "id".into(),
            name: "db".into(),
            local_port: 5432,
            target_host: "postgres".into(),
            target_port: 5432,
            enabled: false,
            warning_id: None,
        };
        let state: SharedState = Arc::new(RwLock::new(vec![tunnel]));

        for (payload, error) in [
            (r#"{"name": " "}"#, "api.error.name_empty"),
            (r#"{"target_host": ""}"#, "api.error.target_host_empty"),
            (r#"{"local_port": 0}"#, "api.error.local_port_range"),
            (r#"{"target_port": 0}"#, "api.error.target_port_range"),
            (r#"{"target_host": "localhost"}"#, "api.error.self_loop"),
        ] {
            let request = serde_json::from_str(payload).unwrap();
            let (status, body) =
                update_tunnel(State(state.clone()), Path("id".into()), Json(request))
                    .await
                    .unwrap_err();

            assert_eq!(status, StatusCode::BAD_REQUEST, "{payload}");
            assert_eq!(body.0.error.id, error);
        }

        let tunnels = state.read().await;
        assert_eq!(tunnels[0].name, "db");
        assert_eq!(tunnels[0].local_port, 5432);
        assert_eq!(tunnels[0].target_host, "postgres");
    }
}
