use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use tokio::signal::unix::{signal, SignalKind};
use tokio::sync::RwLock;

use tailscale_tunnel_manager::discloud::DiscloudState;
use tailscale_tunnel_manager::http::routes::router;
use tailscale_tunnel_manager::net::utils::{bind_address, PANEL_PORT};
use tailscale_tunnel_manager::storage::tunnels_json::load_tunnels;
use tailscale_tunnel_manager::templates::TemplateStore;
use tailscale_tunnel_manager::tunnels::service::restore_tunnels;
use tailscale_tunnel_manager::tunnels::SharedState;

use tailscale_tunnel_manager::tailscale::localapi::get_local_node_info;

#[tokio::main]
async fn main() {
    let _log_guards = tailscale_tunnel_manager::logging::init_logging();

    // As PID 1 in the container, signals are ignored unless handled, even while waiting for login
    tokio::select! {
        _ = run() => {}
        _ = shutdown_signal() => tracing::info!("Shutting down"),
    }
}

async fn shutdown_signal() {
    let mut terminate = signal(SignalKind::terminate()).expect("Failed to listen for SIGTERM");
    tokio::select! {
        _ = terminate.recv() => {}
        _ = tokio::signal::ctrl_c() => {}
    }
}

async fn run() {
    let args: Vec<String> = std::env::args().collect();
    let is_prod = args.contains(&"--prod".to_string())
        || std::env::var("PRODUCTION").unwrap_or_default() == "true";

    let _tailscaled_child = if is_prod {
        tracing::info!("Initializing Tailscale processes...");
        match tailscale_tunnel_manager::tailscale::process::init_tailscale_flow().await {
            Ok(child) => Some(child),
            Err(e) => {
                tracing::error!("Failed to initialize Tailscale: {}", e);
                std::process::exit(1);
            }
        }
    } else {
        None
    };
    tracing::info!(target: "tailscale_tunnel_manager", "Tailscale Tunnel Manager starting...");

    // Load persisted tunnels from disk
    let tunnels = load_tunnels().await;
    tracing::info!(target: "tailscale_tunnel_manager", "Loaded {} tunnel(s) from disk", tunnels.len());

    let state: SharedState = Arc::new(RwLock::new(tunnels));

    // Restore enabled tunnels
    restore_tunnels(&state).await;

    // Build full application with flat routes
    let discloud = Arc::new(DiscloudState::from_env().await);
    let templates = Arc::new(TemplateStore::from_env().await);
    let app: Router = router(state, discloud, templates);

    let bind_addr = SocketAddr::new(bind_address(), PANEL_PORT);
    tracing::info!("Listening on {}", bind_addr);

    match get_local_node_info().await {
        Ok(config) => {
            tailscale_tunnel_manager::logging::print_node_box(&config);
        }
        Err(e) => {
            if is_prod {
                tracing::error!(target: "tailscale_tunnel_manager", "Failed to read LocalAPI node info: {}", e);
            } else {
                tracing::error!(target: "tailscale_tunnel_manager", "Local Tailscale socket not accessible in development mode: {}", e);
            }
        }
    }

    let listener = tokio::net::TcpListener::bind(bind_addr)
        .await
        .expect("Failed to bind to address");

    let service = app.into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, service).await.expect("Server error");
}
