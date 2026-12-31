use std::sync::Arc;

use serde_json::json;
use tokio::sync::RwLock;

use tailscale_tunnel_manager::net::utils::{bind_address, PANEL_PORT};
use tailscale_tunnel_manager::storage::tunnels_json::{load_tunnels, save_tunnels};
use tailscale_tunnel_manager::tunnels::service::restore_tunnels;
use tailscale_tunnel_manager::tunnels::{SharedState, Tunnel};

fn free_port() -> u16 {
    let listener = std::net::TcpListener::bind((bind_address(), 0)).unwrap();
    listener.local_addr().unwrap().port()
}

// Alone in its test binary, since the tunnels path comes from the environment
#[test]
fn saved_tunnels_leading_back_are_disabled_at_startup() {
    let dir = std::env::temp_dir().join(format!("loops-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_var("TUNNELS_PATH", dir.join("tunnels.json"));

    let (a, b, panel, other) = (free_port(), free_port(), free_port(), free_port());
    let tunnels: Vec<Tunnel> = serde_json::from_value(json!([
        { "id": "a", "name": "a", "local_port": a, "target_host": "localhost", "target_port": b, "enabled": true },
        { "id": "b", "name": "b", "local_port": b, "target_host": "127.0.0.1", "target_port": a, "enabled": true },
        { "id": "panel", "name": "panel", "local_port": panel, "target_host": "localhost", "target_port": PANEL_PORT, "enabled": true },
        { "id": "other", "name": "other", "local_port": other, "target_host": "192.0.2.1", "target_port": 5432, "enabled": true },
    ]))
    .unwrap();

    tokio::runtime::Runtime::new().unwrap().block_on(async {
        save_tunnels(&tunnels).await.unwrap();
        let state: SharedState = Arc::new(RwLock::new(load_tunnels().await));
        restore_tunnels(&state).await;

        let saved = load_tunnels().await;
        assert_eq!(saved, *state.read().await);
        let enabled: Vec<bool> = saved.iter().map(|tunnel| tunnel.enabled).collect();
        assert_eq!(enabled, [false, false, false, true]);
    });
    std::fs::remove_dir_all(dir).unwrap();
}
