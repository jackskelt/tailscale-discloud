use std::time::Duration;

use reqwest::header::HeaderValue;
use reqwest::{redirect, StatusCode};
use serde::de::DeserializeOwned;

use crate::discloud::models::{Database, DatabaseList, Envelope, ProjectResponse, VscodeUser};
use crate::discloud::Token;

const DEFAULT_URL: &str = "https://api.discloud.app/v2";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscloudError {
    InvalidToken,
    RateLimited,
    Unreachable,
    /// Unexpected status or a body that could not be understood.
    Api(u16),
}

#[derive(Debug, Clone)]
pub struct DiscloudClient {
    base_url: String,
    http: Option<reqwest::Client>,
}

impl DiscloudClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        // Redirects are refused because reqwest would forward the token header to another host
        let http = reqwest::Client::builder()
            .redirect(redirect::Policy::none())
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .user_agent(concat!(
                env!("CARGO_PKG_NAME"),
                "/",
                env!("CARGO_PKG_VERSION")
            ))
            .build()
            .map_err(|e| tracing::error!(error = %e, "Failed to build the Discloud HTTP client"))
            .ok();

        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http,
        }
    }

    /// Use `DISCLOUD_API_URL` when set, the public API otherwise.
    pub fn from_env() -> Self {
        let url = std::env::var("DISCLOUD_API_URL")
            .ok()
            .filter(|url| !url.trim().is_empty());
        Self::new(url.as_deref().map_or(DEFAULT_URL, str::trim))
    }

    /// The account and its apps.
    pub async fn vscode_user(&self, token: &Token) -> Result<VscodeUser, DiscloudError> {
        self.get::<Envelope<VscodeUser>>(token, "/vscode")
            .await
            .map(|body| body.user)
    }

    /// Databases without their credentials.
    pub async fn databases(&self, token: &Token) -> Result<Vec<Database>, DiscloudError> {
        self.get::<DatabaseList>(token, "/database")
            .await
            .map(|body| body.data)
    }

    /// The ids of the apps in a project.
    pub async fn project_apps(
        &self,
        token: &Token,
        project: &str,
    ) -> Result<Vec<String>, DiscloudError> {
        let path = format!("/projects/{project}");
        self.request::<ProjectResponse>(token, &path, "/projects/{projectID}")
            .await
            .map(|body| body.data.apps.into_iter().map(|app| app.id).collect())
    }

    async fn get<T: DeserializeOwned>(
        &self,
        token: &Token,
        path: &str,
    ) -> Result<T, DiscloudError> {
        self.request(token, path, path).await
    }

    /// `route` is what gets logged, so that `path` can hold ids.
    async fn request<T: DeserializeOwned>(
        &self,
        token: &Token,
        path: &str,
        route: &str,
    ) -> Result<T, DiscloudError> {
        let http = self.http.as_ref().ok_or(DiscloudError::Unreachable)?;
        let mut header =
            HeaderValue::from_str(token.expose()).map_err(|_| DiscloudError::InvalidToken)?;
        header.set_sensitive(true);

        let response = http
            .get(format!("{}{path}", self.base_url))
            .header("api-token", header)
            .send()
            .await
            .map_err(|e| {
                tracing::warn!(path = route, error = %e.without_url(), "Discloud API unreachable");
                DiscloudError::Unreachable
            })?;

        let status = response.status();
        tracing::debug!(
            path = route,
            status = status.as_u16(),
            "Discloud API responded"
        );
        match status {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(DiscloudError::InvalidToken),
            StatusCode::TOO_MANY_REQUESTS => Err(DiscloudError::RateLimited),
            status if !status.is_success() => Err(DiscloudError::Api(status.as_u16())),
            status => {
                let body = response.bytes().await.map_err(|e| {
                    tracing::warn!(path = route, error = %e.without_url(), "Discloud response interrupted");
                    DiscloudError::Unreachable
                })?;
                serde_json::from_slice(&body).map_err(|e| {
                    tracing::warn!(
                        path = route,
                        line = e.line(),
                        column = e.column(),
                        "Unexpected Discloud response"
                    );
                    DiscloudError::Api(status.as_u16())
                })
            }
        }
    }
}
