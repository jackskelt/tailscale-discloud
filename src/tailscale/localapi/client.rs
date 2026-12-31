use reqwest::{header, Method};
use std::sync::OnceLock;

pub const TAILSCALED_SOCKET_ENV: &str = "TAILSCALE_SOCKET";
pub const DEFAULT_TAILSCALED_SOCKET: &str = "/var/run/tailscale/tailscaled.sock";
/// Sent as `Host`, which tailscaled checks; the connection itself goes to the socket.
pub const LOCALAPI_URL: &str = "http://local-tailscaled.sock";

static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

pub fn tailscaled_socket_path() -> String {
    std::env::var(TAILSCALED_SOCKET_ENV).unwrap_or_else(|_| DEFAULT_TAILSCALED_SOCKET.to_string())
}

fn get_client() -> Result<&'static reqwest::Client, String> {
    if let Some(client) = CLIENT.get() {
        return Ok(client);
    }
    let client = reqwest::Client::builder()
        .unix_socket(tailscaled_socket_path())
        .no_proxy()
        .build()
        .map_err(|e| format!("[localapi] Failed to build the HTTP client: {e}"))?;
    Ok(CLIENT.get_or_init(|| client))
}

pub async fn request(method: Method, path: &str, body_bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    tracing::debug!(
        method = ?method,
        path = path,
        "Sending request to local tailscaled socket"
    );
    let mut request = get_client()?.request(method, format!("{LOCALAPI_URL}{path}"));
    if !body_bytes.is_empty() {
        request = request
            .header(header::CONTENT_TYPE, "application/json")
            .body(body_bytes);
    }

    let res = request.send().await.map_err(|e| {
        let msg = format!("[localapi] Request failed for {path}: {e}");
        tracing::debug!(error = %e, "LocalAPI connection or request failed");
        msg
    })?;

    let status = res.status();
    let res_body = res.bytes().await.map_err(|e| {
        let msg = format!("[localapi] Read body failed for {path}: {e}");
        tracing::debug!(error = %e, "Failed to read LocalAPI response body");
        msg
    })?;

    if !status.is_success() {
        let body_str = String::from_utf8_lossy(&res_body);
        let msg = format!("[localapi] HTTP {status} returned for {path}: {body_str}");
        tracing::debug!(http_status = %status, body = %body_str, "LocalAPI returned error status");
        return Err(msg);
    }

    Ok(res_body.to_vec())
}
