mod config;
mod discloud;
mod node;
mod report;
mod templates;
mod test;
mod tunnels;

use std::sync::Arc;

use axum::http::header::{HeaderValue, CACHE_CONTROL, CONTENT_SECURITY_POLICY, X_FRAME_OPTIONS};
use axum::response::Response;
use axum::{middleware, routing::get, routing::post, routing::put, Router};
use tower_http::services::ServeDir;

use crate::build_info::PUBLIC_DIR;
use crate::discloud::DiscloudState;
use crate::http::access_guard::{access_list_from_env, require_allowed_identity};
use crate::http::host_guard::{allowed_hosts_from_env, require_known_host};
use crate::templates::TemplateStore;
use crate::tunnels::SharedState;

pub fn router(
    state: SharedState,
    discloud_state: Arc<DiscloudState>,
    template_store: Arc<TemplateStore>,
) -> Router {
    // Serve static frontend files from public/
    let serve_dir = ServeDir::new(PUBLIC_DIR);

    let mut router = Router::new()
        .route("/api/config", get(config::get_config))
        .route("/api/node", get(node::get_node))
        .route("/api/node/exit-node", put(node::update_exit_node))
        .route(
            "/api/tunnels",
            get(tunnels::list_tunnels).post(tunnels::create_tunnel),
        )
        .route(
            "/api/tunnels/{id}",
            put(tunnels::update_tunnel).delete(tunnels::delete_tunnel),
        )
        .route("/api/test", post(test::test_endpoint))
        .with_state(state.clone())
        .merge(report::routes(
            state,
            discloud_state.clone(),
            template_store.clone(),
        ))
        .merge(templates::routes(template_store))
        .merge(discloud::routes(discloud_state))
        .fallback_service(serve_dir);

    if let Some(list) = access_list_from_env() {
        tracing::info!(
            entries = list.entries().len(),
            "Panel access is restricted to the listed Tailscale users and tags"
        );
        router = router.layer(middleware::from_fn_with_state(
            list,
            require_allowed_identity,
        ));
    }

    router
        .layer(middleware::from_fn_with_state(
            allowed_hosts_from_env(),
            require_known_host,
        ))
        .layer(middleware::map_response(common_headers))
}

/// Keeps other sites from showing the panel in a frame and tricking the user into clicking on it,
/// and browsers from mixing files of two versions: their names do not change between releases.
async fn common_headers(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("frame-ancestors 'none'"),
    );
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response
}
