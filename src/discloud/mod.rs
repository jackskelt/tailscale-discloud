use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::discloud::cache::Cached;
use crate::discloud::models::{Database, VscodeUser};
use crate::storage::discloud_json::{load_settings, save_settings, settings_path, Settings};

mod cache;
pub mod client;
pub mod models;

pub use client::{DiscloudClient, DiscloudError};

const CACHE_MAX_AGE: Duration = Duration::from_secs(60);

/// Discloud API token, redacted from debug output.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Token(String);

impl Token {
    /// Trim the input, rejecting anything that cannot be sent as a header.
    pub fn parse(value: &str) -> Option<Self> {
        let value = value.trim();
        let valid = !value.is_empty() && value.bytes().all(|b| b.is_ascii_graphic());
        valid.then(|| Self(value.to_string()))
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Token(***)")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TokenSource {
    Env,
    Saved,
}

pub struct DiscloudState {
    pub client: DiscloudClient,
    env_token: Option<Token>,
    path: PathBuf,
    settings: RwLock<Settings>,
    user: Cached<VscodeUser>,
    databases: Cached<Vec<Database>>,
    projects: Mutex<ProjectCache>,
}

type ProjectCache = HashMap<String, Arc<Cached<Vec<String>>>>;

impl DiscloudState {
    pub async fn load(client: DiscloudClient, path: PathBuf, env_token: Option<Token>) -> Self {
        let settings = RwLock::new(load_settings(&path).await);
        Self {
            client,
            env_token,
            path,
            settings,
            user: Cached::new(CACHE_MAX_AGE),
            databases: Cached::new(CACHE_MAX_AGE),
            projects: Mutex::default(),
        }
    }

    /// Build the state from the `DISCLOUD_*` environment variables.
    pub async fn from_env() -> Self {
        let env_token = std::env::var_os("DISCLOUD_TOKEN")
            .map(|value| value.to_string_lossy().into_owned())
            .filter(|value| !value.trim().is_empty())
            .and_then(|value| {
                let token = Token::parse(&value);
                if token.is_none() {
                    tracing::warn!("Ignoring malformed DISCLOUD_TOKEN");
                }
                token
            });
        Self::load(DiscloudClient::from_env(), settings_path(), env_token).await
    }

    pub async fn settings(&self) -> Settings {
        self.settings.read().await.clone()
    }

    /// The token in use; one saved through the panel overrides the environment.
    pub async fn token(&self) -> Option<(Token, TokenSource)> {
        match &self.settings.read().await.token {
            Some(token) => Some((token.clone(), TokenSource::Saved)),
            None => self.env_token.clone().map(|t| (t, TokenSource::Env)),
        }
    }

    /// [`DiscloudClient::vscode_user`] through the cache, which `refresh` skips.
    pub async fn vscode_user(
        &self,
        token: &Token,
        refresh: bool,
    ) -> Result<VscodeUser, DiscloudError> {
        let fetch = self.client.vscode_user(token);
        self.user.get(token, refresh, fetch).await
    }

    /// [`DiscloudClient::databases`] through the cache, which `refresh` skips.
    pub async fn databases(
        &self,
        token: &Token,
        refresh: bool,
    ) -> Result<Vec<Database>, DiscloudError> {
        let fetch = self.client.databases(token);
        self.databases.get(token, refresh, fetch).await
    }

    /// [`DiscloudClient::project_apps`] through the cache, which `refresh` skips.
    pub async fn project_apps(
        &self,
        token: &Token,
        project: &str,
        refresh: bool,
    ) -> Result<Vec<String>, DiscloudError> {
        let cache = self
            .projects()
            .entry(project.to_string())
            .or_insert_with(|| Arc::new(Cached::new(CACHE_MAX_AGE)))
            .clone();
        let fetch = self.client.project_apps(token, project);
        cache.get(token, refresh, fetch).await
    }

    pub fn clear_cache(&self) {
        self.user.clear();
        self.databases.clear();
        self.projects().clear();
    }

    fn projects(&self) -> MutexGuard<'_, ProjectCache> {
        self.projects.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Apply a change and persist it, keeping the previous settings if saving fails.
    pub async fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<(), String> {
        let mut current = self.settings.write().await;
        let mut next = current.clone();
        change(&mut next);
        save_settings(&self.path, &next).await?;
        *current = next;
        Ok(())
    }
}
