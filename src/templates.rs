//! Connection templates made by the users. The built-in ones ship with the frontend.

use std::path::PathBuf;

use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::http::errors::{reject, ApiMessage, ApiResult};
use crate::storage::templates_json::{load_templates, save_templates, templates_path};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Template {
    pub id: String,
    pub name: String,
    pub default_port: u16,
    /// Key of an icon bundled with the frontend.
    pub icon: String,
    /// Like `url`, may contain `{host}`, `{port}`, `{user}` and `{database}`, filled in by the frontend.
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub url: String,
}

pub struct TemplateStore {
    path: PathBuf,
    templates: RwLock<Vec<Template>>,
}

impl TemplateStore {
    pub async fn from_env() -> Self {
        Self::load(templates_path()).await
    }

    pub async fn load(path: PathBuf) -> Self {
        let templates = RwLock::new(load_templates(&path).await);
        Self { path, templates }
    }

    pub async fn list(&self) -> Vec<Template> {
        self.templates.read().await.clone()
    }

    /// Apply `change` and persist it, keeping the previous list if either step fails.
    pub async fn update<T>(
        &self,
        change: impl FnOnce(&mut Vec<Template>) -> ApiResult<T>,
    ) -> ApiResult<T> {
        let mut current = self.templates.write().await;
        let mut next = current.clone();
        let result = change(&mut next)?;
        save_templates(&self.path, &next).await.map_err(|e| {
            tracing::error!(error = %e, "Failed to save the templates");
            reject(
                StatusCode::INTERNAL_SERVER_ERROR,
                ApiMessage::new("api.error.template_save_failed"),
            )
        })?;
        *current = next;
        Ok(result)
    }
}
