use std::collections::HashMap;
use std::sync::OnceLock;
use tokio::net::TcpListener;
use tokio::sync::{oneshot, Mutex};
use tokio::task::JoinHandle;

use crate::net::utils::{bind_address, is_port_available};
use crate::storage::tunnels_json::save_tunnels;
use crate::tunnels::{SharedState, Tunnel};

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

                            let target_host_clone = target_host_str.clone();
                            let mut conn_shutdown_rx = conn_shutdown_tx.subscribe();

                            tokio::spawn(async move {
                                let target_addr = format!("{target_host_clone}:{target_port}");
                                let mut target_stream = match tokio::net::TcpStream::connect(&target_addr).await {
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

/// Restore tunnels on boot: for each enabled tunnel whose port is free,
/// attempt **once** to spawn forwarder. If the spawn fails the tunnel is
/// marked `enabled = false` so we never retry in an infinite loop.
pub async fn restore_tunnels(state: &SharedState) {
    let mut tunnels = state.write().await;
    let total = tunnels.len();
    let mut restored = 0u32;
    let mut failed = 0u32;

    tracing::info!(total = total, "Restoring active tunnels on startup");

    for tunnel in tunnels.iter_mut() {
        if !tunnel.enabled {
            tracing::debug!(
                name = %tunnel.name,
                local_port = tunnel.local_port,
                "Tunnel is disabled; skipping"
            );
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
}
