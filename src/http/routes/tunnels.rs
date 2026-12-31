use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use uuid::Uuid;

use crate::{
    http::errors::{reject, ApiErrorResponse, ApiMessage, ApiResult},
    tunnels::service::TunnelSpawnError,
};

use crate::net::reachability::{check_target_reachability, ReachabilityResult};

use crate::http::routes::templates::is_single_line;
use crate::net::utils::{is_port_available, resolves_to_this_machine};

use crate::storage::tunnels_json::save_tunnels;
use crate::tunnels::service::{is_own_port, spawn_tcp_tunnel, stop_tunnel};
use crate::tunnels::{
    CreateTunnelRequest, SharedState, Tunnel, TunnelResponse, UpdateTunnelRequest,
};

fn spawn_error(error: TunnelSpawnError) -> (StatusCode, Json<ApiErrorResponse>) {
    let (status, message) = match error {
        TunnelSpawnError::AddrInUse(port) => (
            StatusCode::CONFLICT,
            ApiMessage::new("api.error.port_in_use").param("port", port),
        ),
        TunnelSpawnError::Other(detail) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            ApiMessage::new("api.error.tunnel_failed").param("detail", detail),
        ),
    };
    reject(status, message)
}

const MAX_TUNNELS: usize = 1000;
const NAME_MAX: usize = 100;
/// The longest name DNS allows.
const HOST_MAX: usize = 253;

fn invalid(message: ApiMessage) -> (StatusCode, Json<ApiErrorResponse>) {
    tracing::debug!("Rejected: {}", message.id);
    reject(StatusCode::BAD_REQUEST, message)
}

fn check_name(name: &str) -> ApiResult<()> {
    if name.is_empty() {
        return Err(invalid(ApiMessage::new("api.error.name_empty")));
    }
    if !is_single_line(name, NAME_MAX) {
        return Err(invalid(
            ApiMessage::new("api.error.name_invalid").param("max", NAME_MAX),
        ));
    }
    Ok(())
}

fn check_target_host(host: &str) -> ApiResult<()> {
    if host.is_empty() {
        return Err(invalid(ApiMessage::new("api.error.target_host_empty")));
    }
    if !is_single_line(host, HOST_MAX) {
        return Err(invalid(
            ApiMessage::new("api.error.target_host_invalid").param("max", HOST_MAX),
        ));
    }
    Ok(())
}

fn check_ports(local_port: u16, target_port: u16) -> ApiResult<()> {
    if local_port == 0 {
        return Err(invalid(ApiMessage::new("api.error.local_port_range")));
    }
    if target_port == 0 {
        return Err(invalid(ApiMessage::new("api.error.target_port_range")));
    }
    Ok(())
}

/// What the network says about a target. Slow, so it is gathered without holding the tunnels.
struct Probe {
    on_this_machine: bool,
    /// `None` when the tunnel will not run.
    reachability: Option<ReachabilityResult>,
}

async fn probe(tunnel: &Tunnel) -> Probe {
    let reachability = async {
        if !tunnel.enabled {
            return None;
        }
        Some(check_target_reachability(&tunnel.target_host, tunnel.target_port).await)
    };
    let (on_this_machine, reachability) =
        tokio::join!(resolves_to_this_machine(&tunnel.target_host), reachability);
    Probe {
        on_this_machine,
        reachability,
    }
}

impl Probe {
    /// Refuse a target that is the panel, the tunnel itself or one of the `others`.
    fn check_loop<'a>(
        &self,
        tunnel: &Tunnel,
        others: impl IntoIterator<Item = &'a Tunnel>,
    ) -> ApiResult<()> {
        let port = tunnel.target_port;
        if self.on_this_machine && (port == tunnel.local_port || is_own_port(port, others)) {
            return Err(invalid(
                ApiMessage::new("api.error.self_loop")
                    .param("host", tunnel.target_host.clone())
                    .param("port", port),
            ));
        }
        Ok(())
    }

    /// Refuse an unreachable host, and warn when only the port is closed.
    fn into_warning(self, tunnel: &Tunnel) -> ApiResult<Option<ApiMessage>> {
        match self.reachability {
            None | Some(ReachabilityResult::Reachable) => Ok(None),
            Some(ReachabilityResult::HostReachablePortClosed) => Ok(Some(
                ApiMessage::new("api.warning.port_closed")
                    .param("host", tunnel.target_host.clone())
                    .param("port", tunnel.target_port),
            )),
            Some(ReachabilityResult::HostUnreachable(reason)) => {
                tracing::debug!("Rejected: host {} unreachable", tunnel.target_host);
                Err(reject(
                    StatusCode::BAD_GATEWAY,
                    ApiMessage::new("api.error.host_unreachable")
                        .param("host", tunnel.target_host.clone())
                        .param("reason", reason),
                ))
            }
        }
    }
}

/// Refuse a local port taken by one of the `others` or by something else on the system.
async fn check_port_free<'a>(
    port: u16,
    others: impl IntoIterator<Item = &'a Tunnel>,
) -> ApiResult<()> {
    let taken = if others.into_iter().any(|t| t.local_port == port) {
        "api.error.port_assigned"
    } else if !is_port_available(port).await {
        "api.error.port_in_use"
    } else {
        return Ok(());
    };
    tracing::debug!("Rejected: port {port}, {taken}");
    Err(reject(
        StatusCode::CONFLICT,
        ApiMessage::new(taken).param("port", port),
    ))
}

const SERVICE_MAX: usize = 64;

/// The template id to store, where a blank one means none.
fn parse_service(service: &str) -> ApiResult<Option<String>> {
    let service = service.trim();
    let is_id = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    if service.len() > SERVICE_MAX || !service.chars().all(is_id) {
        return Err(reject(
            StatusCode::BAD_REQUEST,
            ApiMessage::new("api.error.service_invalid").param("max", SERVICE_MAX),
        ));
    }
    Ok((!service.is_empty()).then(|| service.to_string()))
}

#[tracing::instrument(skip(state))]
pub async fn list_tunnels(State(state): State<SharedState>) -> Json<Vec<Tunnel>> {
    tracing::debug!("GET /api/tunnels");
    let tunnels = state.read().await;
    tracing::debug!("Returning {} tunnel(s)", tunnels.len());

    Json(tunnels.clone())
}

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

    let mut tunnel = Tunnel {
        id: Uuid::new_v4().to_string(),
        name: payload.name.trim().to_string(),
        local_port: payload.local_port,
        target_host: payload.target_host.trim().to_string(),
        target_port: payload.target_port,
        enabled: payload.enabled,
        warning_id: None,
        service: parse_service(payload.service.as_deref().unwrap_or_default())?,
    };
    check_name(&tunnel.name)?;
    check_target_host(&tunnel.target_host)?;
    check_ports(tunnel.local_port, tunnel.target_port)?;

    let probe = probe(&tunnel).await;
    let mut tunnels = state.write().await;

    if tunnels.len() >= MAX_TUNNELS {
        return Err(reject(
            StatusCode::CONFLICT,
            ApiMessage::new("api.error.tunnel_limit").param("max", MAX_TUNNELS),
        ));
    }
    probe.check_loop(&tunnel, tunnels.iter())?;
    check_port_free(tunnel.local_port, tunnels.iter()).await?;
    let warning = probe.into_warning(&tunnel)?;
    tunnel.warning_id = warning.as_ref().map(|warning| warning.id.clone());

    if tunnel.enabled {
        spawn_tcp_tunnel(tunnel.local_port, &tunnel.target_host, tunnel.target_port)
            .await
            .map_err(|e| {
                tracing::error!("tcp tunnel failed for '{}': {e}", tunnel.name);
                spawn_error(e)
            })?;
    }

    tunnels.push(tunnel.clone());

    if let Err(e) = save_tunnels(&tunnels).await {
        tracing::error!("Persistence failed (tunnel IS running): {e}");
    }

    tracing::info!("Created tunnel '{}' id={}", tunnel.name, tunnel.id);

    let response = TunnelResponse { tunnel, warning };

    Ok((StatusCode::CREATED, Json(response)))
}

fn find(tunnels: &[Tunnel], id: &str) -> ApiResult<usize> {
    tunnels.iter().position(|t| t.id == id).ok_or_else(|| {
        tracing::debug!("Not found");
        reject(
            StatusCode::NOT_FOUND,
            ApiMessage::new("api.error.tunnel_not_found").param("id", id),
        )
    })
}

/// Whether the two tunnels listen on a different port or lead elsewhere.
fn route_changed(a: &Tunnel, b: &Tunnel) -> bool {
    a.local_port != b.local_port || a.target_host != b.target_host || a.target_port != b.target_port
}

/// Swap the running tunnel `old` for `new`, putting `old` back if `new` cannot start.
async fn restart(old: &Tunnel, new: &Tunnel) -> Result<(), TunnelSpawnError> {
    if old.enabled {
        stop_tunnel(old.local_port).await;
    }
    if !new.enabled {
        return Ok(());
    }
    let spawned = spawn_tcp_tunnel(new.local_port, &new.target_host, new.target_port).await;
    if spawned.is_err() && old.enabled {
        let restored = spawn_tcp_tunnel(old.local_port, &old.target_host, old.target_port);
        if let Err(e) = restored.await {
            tracing::error!("Failed to restore the previous tunnel: {e}");
        }
    }
    spawned
}

/// Apply the fields present in `payload`. Only new texts are checked, as older versions had no limits.
fn merge(current: &Tunnel, payload: &UpdateTunnelRequest) -> ApiResult<Tunnel> {
    let mut tunnel = current.clone();
    if let Some(name) = payload.name.as_deref().map(str::trim) {
        if name != current.name {
            check_name(name)?;
            tunnel.name = name.to_string();
        }
    }
    if let Some(host) = payload.target_host.as_deref().map(str::trim) {
        if host != current.target_host {
            check_target_host(host)?;
            tunnel.target_host = host.to_string();
        }
    }
    tunnel.local_port = payload.local_port.unwrap_or(current.local_port);
    tunnel.target_port = payload.target_port.unwrap_or(current.target_port);
    check_ports(tunnel.local_port, tunnel.target_port)?;
    tunnel.enabled = payload.enabled.unwrap_or(current.enabled);
    if let Some(service) = payload.service.as_deref() {
        tunnel.service = parse_service(service)?;
    }
    Ok(tunnel)
}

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

    let (mut tunnels, index, updated, warning) = loop {
        let tunnels = state.read().await;
        let current = tunnels[find(&tunnels, &id)?].clone();
        drop(tunnels);

        let mut updated = merge(&current, &payload)?;
        let probe = if route_changed(&current, &updated) || (updated.enabled && !current.enabled) {
            Some(probe(&updated).await)
        } else {
            None
        };

        let tunnels = state.write().await;
        let index = find(&tunnels, &id)?;
        // Changed by someone else during the probe, so the answer may be about another target
        if tunnels[index] != current {
            continue;
        }

        let others = || tunnels.iter().filter(|t| t.id != id);
        if let Some(probe) = &probe {
            probe.check_loop(&updated, others())?;
        }
        if updated.local_port != current.local_port {
            check_port_free(updated.local_port, others()).await?;
        }
        let mut warning = None;
        if let Some(probe) = probe {
            warning = probe.into_warning(&updated)?;
            updated.warning_id = warning.as_ref().map(|warning| warning.id.clone());
        } else if !updated.enabled {
            updated.warning_id = None;
        }
        break (tunnels, index, updated, warning);
    };

    let old = &tunnels[index];
    // A restart drops the open connections, which a new name or type is no reason for
    if old.enabled != updated.enabled || route_changed(old, &updated) {
        restart(old, &updated).await.map_err(|e| {
            tracing::error!("tunnel failed: {e}");
            spawn_error(e)
        })?;
    }

    tunnels[index] = updated.clone();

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

#[tracing::instrument(skip(state), fields(id = %id))]
pub async fn delete_tunnel(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    tracing::debug!(id = %id, "DELETE /api/tunnels/{id}");

    let mut tunnels = state.write().await;

    let index = find(&tunnels, &id)?;
    let tunnel = &tunnels[index];
    let name = tunnel.name.clone();

    if tunnel.enabled {
        stop_tunnel(tunnel.local_port).await;
    }

    tunnels.remove(index);

    if let Err(e) = save_tunnels(&tunnels).await {
        tracing::error!("Persistence failed: {e}");
    }

    tracing::info!("Deleted tunnel '{}' id={}", name, id);

    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use serde_json::json;
    use tokio::sync::RwLock;

    use super::*;
    use crate::net::utils::{bind_address, PANEL_PORT};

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
            service: None,
        }]));

        let (status, body) = create_tunnel(
            State(state),
            Json(CreateTunnelRequest {
                name: "other".into(),
                local_port: port,
                target_host: "postgres".into(),
                target_port: 5432,
                enabled: true,
                service: None,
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
            service: None,
        };
        let state: SharedState = Arc::new(RwLock::new(vec![tunnel]));

        for (payload, error) in [
            (r#"{"name": " "}"#, "api.error.name_empty"),
            (r#"{"target_host": ""}"#, "api.error.target_host_empty"),
            (r#"{"local_port": 0}"#, "api.error.local_port_range"),
            (r#"{"target_port": 0}"#, "api.error.target_port_range"),
            (r#"{"target_host": "localhost"}"#, "api.error.self_loop"),
            (r#"{"name": "two\nlines"}"#, "api.error.name_invalid"),
            (
                r#"{"target_host": "a\tb"}"#,
                "api.error.target_host_invalid",
            ),
            (r#"{"service": "not an id"}"#, "api.error.service_invalid"),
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

    fn saved(id: &str, local_port: u16, target_host: &str, target_port: u16) -> Tunnel {
        Tunnel {
            id: id.into(),
            name: id.into(),
            local_port,
            target_host: target_host.into(),
            target_port,
            enabled: false,
            warning_id: None,
            service: None,
        }
    }

    fn request(local_port: u16, target_host: &str, target_port: u16) -> CreateTunnelRequest {
        CreateTunnelRequest {
            name: "new".into(),
            local_port,
            target_host: target_host.into(),
            target_port,
            enabled: false,
            service: None,
        }
    }

    #[tokio::test]
    async fn a_tunnel_cannot_lead_to_the_panel_or_to_a_tunnel() {
        let state: SharedState = Arc::new(RwLock::new(vec![
            saved("a", 45101, "db.example", 5432),
            saved("b", 45102, "db.example", 5432),
        ]));

        for (host, port) in [
            ("localhost", PANEL_PORT),
            ("127.1", 45101),
            ("::ffff:127.0.0.1", 45101),
            ("0.0.0.0", 45103),
        ] {
            let created = create_tunnel(State(state.clone()), Json(request(45103, host, port)));
            let (status, body) = created.await.unwrap_err();
            assert_eq!(status, StatusCode::BAD_REQUEST, "{host}:{port}");
            assert_eq!(body.0.error.id, "api.error.self_loop");
        }

        let change = json!({ "target_host": "127.0.0.1", "target_port": 45102 });
        let change = Json(serde_json::from_value(change).unwrap());
        let (_, body) = update_tunnel(State(state.clone()), Path("a".into()), change)
            .await
            .unwrap_err();
        assert_eq!(body.0.error.id, "api.error.self_loop");
        assert_eq!(state.read().await[0].target_host, "db.example");
    }

    #[tokio::test]
    async fn long_texts_and_too_many_tunnels_are_refused() {
        let state = SharedState::default();
        let mut long_name = request(45101, "192.0.2.1", 5432);
        long_name.name = "n".repeat(NAME_MAX + 1);
        let long_host = request(45101, &"h".repeat(HOST_MAX + 1), 5432);
        for (payload, error) in [
            (long_name, "api.error.name_invalid"),
            (long_host, "api.error.target_host_invalid"),
        ] {
            let created = create_tunnel(State(state.clone()), Json(payload));
            assert_eq!(created.await.unwrap_err().1 .0.error.id, error);
        }

        *state.write().await = vec![saved("a", 45102, "192.0.2.1", 5432); MAX_TUNNELS];
        let created = create_tunnel(State(state), Json(request(45101, "192.0.2.1", 5432)));
        assert_eq!(
            created.await.unwrap_err().1 .0.error.id,
            "api.error.tunnel_limit"
        );
    }

    #[test]
    fn texts_saved_by_older_versions_do_not_block_other_changes() {
        let mut tunnel = saved("a", 45101, &"h".repeat(HOST_MAX + 1), 5432);
        tunnel.name = "n".repeat(NAME_MAX + 1);

        let change =
            json!({ "name": tunnel.name, "target_host": tunnel.target_host, "service": "mysql" });
        let merged = merge(&tunnel, &serde_json::from_value(change).unwrap()).unwrap();

        assert_eq!(merged.name, tunnel.name);
        assert_eq!(merged.service.as_deref(), Some("mysql"));
    }

    #[tokio::test]
    async fn a_slow_target_does_not_hold_the_tunnels() {
        // A full backlog, so that further connections wait
        let socket = tokio::net::TcpSocket::new_v4().unwrap();
        socket.bind("127.0.0.1:0".parse().unwrap()).unwrap();
        let listener = socket.listen(1).unwrap();
        let address = listener.local_addr().unwrap();
        for _ in 0..8 {
            tokio::spawn(async move {
                let _open = tokio::net::TcpStream::connect(address).await;
                std::future::pending::<()>().await;
            });
        }
        tokio::time::sleep(Duration::from_millis(200)).await;

        let state = SharedState::default();
        let mut slow = request(45101, "127.0.0.1", address.port());
        slow.enabled = true;
        let creation = tokio::spawn(create_tunnel(State(state.clone()), Json(slow)));
        tokio::time::sleep(Duration::from_millis(200)).await;

        assert!(!creation.is_finished());
        assert!(state.try_write().is_ok());
        creation.abort();
    }

    #[tokio::test]
    async fn a_tunnel_that_cannot_be_replaced_keeps_running() {
        let free = tokio::net::TcpListener::bind((bind_address(), 0))
            .await
            .unwrap();
        let port = free.local_addr().unwrap().port();
        drop(free);
        let taken = tokio::net::TcpListener::bind((bind_address(), 0))
            .await
            .unwrap();
        let mut old = saved("a", port, "192.0.2.1", 5432);
        old.enabled = true;
        let mut new = old.clone();
        new.local_port = taken.local_addr().unwrap().port();
        restart(&saved("a", port, "192.0.2.1", 5432), &old)
            .await
            .unwrap();

        let failed = restart(&old, &new).await;

        assert!(matches!(failed, Err(TunnelSpawnError::AddrInUse(_))));
        assert!(!is_port_available(port).await);
        stop_tunnel(port).await;
    }
}
