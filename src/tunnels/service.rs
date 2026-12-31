use std::collections::{HashMap, HashSet};
use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use tokio::net::{lookup_host, TcpListener, TcpStream};
use tokio::sync::{oneshot, Mutex, Semaphore};
use tokio::task::{JoinHandle, JoinSet};

use crate::net::utils::{
    bind_address, is_local_address, is_port_available, resolves_to_this_machine, PANEL_PORT,
};
use crate::storage::tunnels_json::save_tunnels;
use crate::tunnels::{SharedState, Tunnel};

/// Per tunnel. Also ends loops through another machine, which cannot be recognized by address.
const MAX_CONNECTIONS: usize = 256;

#[derive(Debug)]
pub enum TunnelSpawnError {
    AddrInUse(u16),
    Other(String),
}

impl std::fmt::Display for TunnelSpawnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AddrInUse(port) => write!(f, "Port {port} is already in use on the system"),
            Self::Other(msg) => write!(f, "{msg}"),
        }
    }
}

struct ActiveTunnel {
    shutdown: oneshot::Sender<()>,
    listener_task: JoinHandle<()>,
}

static ACTIVE_TUNNELS: OnceLock<Mutex<HashMap<u16, ActiveTunnel>>> = OnceLock::new();

fn get_active_tunnels() -> &'static Mutex<HashMap<u16, ActiveTunnel>> {
    ACTIVE_TUNNELS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Whether `port` is where the panel or one of `tunnels` listens.
pub fn is_own_port<'a>(port: u16, tunnels: impl IntoIterator<Item = &'a Tunnel>) -> bool {
    port == PANEL_PORT || tunnels.into_iter().any(|tunnel| tunnel.local_port == port)
}

/// Connect to a tunnel target, unless it leads back to the panel or to a running tunnel.
pub(crate) async fn connect_target(host: &str, port: u16) -> io::Result<TcpStream> {
    // Checked on every connection because a name may resolve to something else later
    let addresses: Vec<SocketAddr> = lookup_host(format!("{host}:{port}")).await?.collect();
    let own_port = port == PANEL_PORT || get_active_tunnels().lock().await.contains_key(&port);
    if own_port && addresses.iter().copied().any(is_local_address) {
        return Err(io::Error::other("the target is this panel itself"));
    }
    TcpStream::connect(&addresses[..]).await
}

/// Spawn a TCP tunnel task that forwards `local_port` -> `target_host:target_port`.
pub async fn spawn_tcp_tunnel(
    local_port: u16,
    target_host: &str,
    target_port: u16,
) -> Result<(), TunnelSpawnError> {
    let target_host_str = target_host.to_string();
    tracing::debug!(
        local_port = local_port,
        target = %format!("{target_host_str}:{target_port}"),
        "Spawning tunnel listener"
    );

    // Bind TCP listener synchronously before spawning.
    // If the port is already in use or permission is denied, it fails immediately.
    let listener = TcpListener::bind((bind_address(), local_port))
        .await
        .map_err(|e| {
            tracing::debug!(local_port = local_port, error = %e, "Bind error");
            if e.kind() == std::io::ErrorKind::AddrInUse {
                TunnelSpawnError::AddrInUse(local_port)
            } else {
                TunnelSpawnError::Other(format!("Failed to bind local port {local_port}: {e}"))
            }
        })?;

    let (shutdown_tx, mut shutdown_rx) = oneshot::channel::<()>();

    let listener_task = tokio::spawn(async move {
        tracing::trace!(local_port = local_port, "tunnel background loop started");

        let (conn_shutdown_tx, _) = tokio::sync::broadcast::channel::<()>(1);
        let slots = Arc::new(Semaphore::new(MAX_CONNECTIONS));

        loop {
            tokio::select! {
                _ = &mut shutdown_rx => {
                    tracing::trace!(local_port = local_port, "tunnel received shutdown signal");
                    break;
                }
                accept_res = listener.accept() => {
                    match accept_res {
                        Ok((mut client_stream, client_addr)) => {
                            tracing::trace!(
                                local_port = local_port,
                                client_addr = %client_addr,
                                "Accepted client connection"
                            );

                            let Ok(slot) = slots.clone().try_acquire_owned() else {
                                tracing::debug!(local_port, "Connection limit reached");
                                continue;
                            };
                            let target_host_clone = target_host_str.clone();
                            let mut conn_shutdown_rx = conn_shutdown_tx.subscribe();

                            tokio::spawn(async move {
                                let _slot = slot;
                                let target_addr = format!("{target_host_clone}:{target_port}");
                                let mut target_stream = match connect_target(&target_host_clone, target_port).await {
                                    Ok(s) => s,
                                    Err(e) => {
                                        tracing::trace!(
                                            client_addr = %client_addr,
                                            target_addr = %target_addr,
                                            error = %e,
                                            "Failed to connect to target host"
                                        );
                                        return;
                                    }
                                };

                                tracing::trace!(
                                    client_addr = %client_addr,
                                    target_addr = %target_addr,
                                    "Connected to target, starting bidirectional copy"
                                );

                                tokio::select! {
                                    res = tokio::io::copy_bidirectional(&mut client_stream, &mut target_stream) => {
                                        match res {
                                            Ok((c2t, t2c)) => {
                                                tracing::trace!(
                                                    client_addr = %client_addr,
                                                    c2t = c2t,
                                                    t2c = t2c,
                                                    "Connection closed normally"
                                                );
                                            }
                                            Err(e) => {
                                                tracing::trace!(
                                                    client_addr = %client_addr,
                                                    error = %e,
                                                    "Connection error during copy"
                                                );
                                            }
                                        }
                                    }
                                    _ = conn_shutdown_rx.recv() => {
                                        tracing::trace!(
                                            client_addr = %client_addr,
                                            "Active connection shut down due to tunnel shutdown"
                                        );
                                    }
                                }
                            });
                        }
                        Err(e) => {
                            tracing::trace!(local_port = local_port, error = %e, "Failed to accept connection");
                            // Out of file descriptors, accept fails again at once
                            tokio::time::sleep(Duration::from_millis(100)).await;
                        }
                    }
                }
            }
        }

        let _ = conn_shutdown_tx.send(());
        tracing::trace!(local_port = local_port, "tunnel background loop stopped");
    });

    let tunnel = ActiveTunnel {
        shutdown: shutdown_tx,
        listener_task,
    };
    let mut active = get_active_tunnels().lock().await;
    if active.insert(local_port, tunnel).is_some() {
        tracing::warn!(
            local_port,
            "Replaced existing tunnel registration on this port"
        );
    }

    tracing::debug!(local_port, "Tunnel spawned successfully");

    Ok(())
}

/// Stop the tunnel on `local_port`, returning once the port has been released.
pub async fn stop_tunnel(local_port: u16) {
    let Some(tunnel) = get_active_tunnels().lock().await.remove(&local_port) else {
        tracing::debug!(local_port, "No active tunnel on this port");
        return;
    };

    let _ = tunnel.shutdown.send(());
    if let Err(e) = tunnel.listener_task.await {
        tracing::error!(local_port, error = %e, "Tunnel task failed while stopping");
    }
}

/// Ids of the enabled tunnels whose target is the panel or another tunnel.
async fn tunnels_leading_back(tunnels: &[Tunnel]) -> HashSet<String> {
    let mut lookups = JoinSet::new();
    for tunnel in tunnels {
        if tunnel.enabled && is_own_port(tunnel.target_port, tunnels) {
            let (id, host) = (tunnel.id.clone(), tunnel.target_host.clone());
            lookups.spawn(async move { resolves_to_this_machine(&host).await.then_some(id) });
        }
    }
    lookups.join_all().await.into_iter().flatten().collect()
}

/// Restore tunnels on boot: for each enabled tunnel whose port is free,
/// attempt **once** to spawn forwarder. If the spawn fails the tunnel is
/// marked `enabled = false` so we never retry in an infinite loop.
pub async fn restore_tunnels(state: &SharedState) {
    let mut tunnels = state.write().await;
    let total = tunnels.len();
    let mut restored = 0u32;
    let mut failed = 0u32;

    tracing::info!(total = total, "Restoring active tunnels on startup");

    let leading_back = tunnels_leading_back(&tunnels).await;
    for tunnel in tunnels.iter_mut() {
        if !tunnel.enabled {
            tracing::debug!(
                name = %tunnel.name,
                local_port = tunnel.local_port,
                "Tunnel is disabled; skipping"
            );
            continue;
        }

        if leading_back.contains(&tunnel.id) {
            tracing::warn!(
                name = %tunnel.name,
                local_port = tunnel.local_port,
                "Target is the panel or another tunnel; disabling tunnel"
            );
            tunnel.enabled = false;
            failed += 1;
            continue;
        }

        tracing::trace!(
            name = %tunnel.name,
            local_port = tunnel.local_port,
            "Checking system port availability"
        );
        if !is_port_available(tunnel.local_port).await {
            tracing::warn!(
                name = %tunnel.name,
                local_port = tunnel.local_port,
                "Port is already in use; disabling tunnel"
            );
            tunnel.enabled = false;
            failed += 1;
            continue;
        }

        tracing::debug!(
            name = %tunnel.name,
            local_port = tunnel.local_port,
            target = %format!("{}:{}", tunnel.target_host, tunnel.target_port),
            "Spawning tunnel"
        );
        match spawn_tcp_tunnel(tunnel.local_port, &tunnel.target_host, tunnel.target_port).await {
            Ok(()) => {
                tracing::debug!(name = %tunnel.name, "Tunnel successfully restored");
                restored += 1;
            }
            Err(e) => {
                tracing::warn!(
                    name = %tunnel.name,
                    error = %e,
                    "Failed to restore tunnel; marking as disabled"
                );
                tunnel.enabled = false;
                failed += 1;
            }
        }
    }

    tracing::info!(
        restored = restored,
        failed = failed,
        skipped = (total as u32 - restored - failed),
        "Boot-time tunnel restoration complete"
    );

    // Persist updated state (disabled tunnels that failed to restore).
    if failed > 0 {
        let tunnels_slice: &[Tunnel] = &tunnels;
        tracing::debug!("Persisting updated tunnel configurations after failures");
        if let Err(e) = save_tunnels(tunnels_slice).await {
            tracing::error!(error = %e, "Failed to persist updated state after restore");
        }
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpStream;

    use super::*;

    #[tokio::test]
    async fn forwards_traffic_and_releases_the_port_on_stop() {
        let target = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let target_port = target.local_addr().unwrap().port();
        tokio::spawn(async move {
            let (mut stream, _) = target.accept().await.unwrap();
            stream.write_all(b"pong").await.unwrap();
        });

        let probe = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let local_port = probe.local_addr().unwrap().port();
        drop(probe);

        spawn_tcp_tunnel(local_port, "127.0.0.1", target_port)
            .await
            .unwrap();

        let mut client = TcpStream::connect(("127.0.0.1", local_port)).await.unwrap();
        let mut reply = [0; 4];
        client.read_exact(&mut reply).await.unwrap();
        assert_eq!(&reply, b"pong");

        stop_tunnel(local_port).await;
        assert!(is_port_available(local_port).await);
    }

    async fn free_port() -> u16 {
        let probe = TcpListener::bind("127.0.0.1:0").await.unwrap();
        probe.local_addr().unwrap().port()
    }

    fn tunnel(id: &str, local_port: u16, target_host: &str, target_port: u16) -> Tunnel {
        Tunnel {
            id: id.into(),
            name: id.into(),
            local_port,
            target_host: target_host.into(),
            target_port,
            enabled: true,
            warning_id: None,
            service: None,
        }
    }

    #[tokio::test]
    async fn running_tunnels_never_connect_to_each_other() {
        let (a, b) = (free_port().await, free_port().await);
        // As if both names had started to resolve to this machine after being accepted
        spawn_tcp_tunnel(a, "localhost", b).await.unwrap();
        spawn_tcp_tunnel(b, "localhost", a).await.unwrap();

        let mut client = TcpStream::connect(("127.0.0.1", a)).await.unwrap();
        let read = tokio::time::timeout(Duration::from_secs(5), client.read(&mut [0; 1])).await;
        assert!(matches!(read.unwrap(), Ok(0) | Err(_)));
        assert!(connect_target("127.0.0.1", b).await.is_err());

        stop_tunnel(a).await;
        stop_tunnel(b).await;
    }

    #[tokio::test]
    async fn a_tunnel_refuses_connections_over_its_limit() {
        let target = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let target_port = target.local_addr().unwrap().port();
        let local_port = free_port().await;
        spawn_tcp_tunnel(local_port, "127.0.0.1", target_port)
            .await
            .unwrap();

        let mut open = Vec::new();
        for _ in 0..MAX_CONNECTIONS {
            let client = TcpStream::connect(("127.0.0.1", local_port)).await.unwrap();
            open.push((client, target.accept().await.unwrap()));
        }
        let mut extra = TcpStream::connect(("127.0.0.1", local_port)).await.unwrap();
        let read = tokio::time::timeout(Duration::from_secs(5), extra.read(&mut [0; 1])).await;
        assert!(matches!(read.unwrap(), Ok(0) | Err(_)));

        stop_tunnel(local_port).await;
    }

    #[tokio::test]
    async fn finds_saved_tunnels_leading_back() {
        let tunnels = [
            tunnel("a", 45001, "127.0.0.1", 45002),
            tunnel("b", 45002, "localhost", 45001),
            tunnel("panel", 45003, "127.0.0.2", PANEL_PORT),
            tunnel("same port elsewhere", 45004, "192.0.2.1", 45001),
            tunnel("other local service", 45005, "127.0.0.1", 45999),
        ];
        let found = tunnels_leading_back(&tunnels).await;
        assert_eq!(found, HashSet::from(["a", "b", "panel"].map(String::from)));
    }
}
