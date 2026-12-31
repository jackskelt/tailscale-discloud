use std::collections::BTreeMap;
use std::fs::Permissions;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;

use crate::discloud::Token;
use crate::storage::files::{back_up_invalid, with_suffix};

const OWNER_ONLY: u32 = 0o600;

/// Discloud integration settings persisted between restarts.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub token: Option<Token>,
    pub panel_app_id: Option<String>,
    pub app_hostnames: BTreeMap<String, String>,
}

/// `DISCLOUD_SETTINGS_PATH`, or `discloud.json` next to the tunnels file.
pub fn settings_path() -> PathBuf {
    if let Some(path) = std::env::var_os("DISCLOUD_SETTINGS_PATH")
        .filter(|path| !path.to_string_lossy().trim().is_empty())
    {
        return path.into();
    }
    let tunnels = std::env::var_os("TUNNELS_PATH").unwrap_or_else(|| "./tunnels.json".into());
    Path::new(&tunnels).with_file_name("discloud.json")
}

/// Load the settings, starting empty if there is no usable file.
pub async fn load_settings(path: &Path) -> Settings {
    match tokio::fs::read_to_string(path).await {
        Ok(contents) => match serde_json::from_str(&contents) {
            Ok(settings) => return settings,
            // The serde message can quote file values, which may include the token
            Err(e) => {
                tracing::error!(path = %path.display(), line = e.line(), column = e.column(), "Invalid Discloud settings file")
            }
        },
        Err(e) if e.kind() == ErrorKind::NotFound => return Settings::default(),
        Err(e) => {
            tracing::error!(path = %path.display(), error = %e, "Could not read Discloud settings")
        }
    }

    if let Some(backup) = back_up_invalid(path).await {
        if let Err(e) =
            tokio::fs::set_permissions(&backup, Permissions::from_mode(OWNER_ONLY)).await
        {
            tracing::warn!(error = %e, "Failed to restrict the settings backup");
        }
    }
    Settings::default()
}

/// Atomically persist the settings in a file only the owner can read.
pub async fn save_settings(path: &Path, settings: &Settings) -> Result<(), String> {
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("JSON serialization error: {e}"))?;

    let temp = with_suffix(path, ".tmp");
    write_private(&temp, json.as_bytes())
        .await
        .map_err(|e| format!("Failed to write {}: {e}", temp.display()))?;
    tokio::fs::rename(&temp, path)
        .await
        .map_err(|e| format!("Failed to replace {}: {e}", path.display()))
}

async fn write_private(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    // A leftover file would keep its old permissions, so it is recreated
    match tokio::fs::remove_file(path).await {
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let mut file = tokio::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(OWNER_ONLY)
        .open(path)
        .await?;
    file.write_all(contents).await?;
    file.sync_all().await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("discloud-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn mode(path: &Path) -> u32 {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[tokio::test]
    async fn saves_privately_and_loads_back() {
        let dir = temp_dir();
        let path = dir.join("discloud.json");
        std::fs::write(with_suffix(&path, ".tmp"), "stale").unwrap();
        let settings = Settings {
            token: Token::parse("secret"),
            panel_app_id: Some("1".into()),
            app_hostnames: BTreeMap::from([("2".into(), "my-app".into())]),
        };

        save_settings(&path, &settings).await.unwrap();
        let loaded = load_settings(&path).await;

        assert_eq!(loaded.token.unwrap().expose(), "secret");
        assert_eq!(loaded.panel_app_id.as_deref(), Some("1"));
        assert_eq!(loaded.app_hostnames["2"], "my-app");
        assert_eq!(mode(&path), OWNER_ONLY);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn backs_up_an_unusable_file_privately() {
        // The second one is not UTF-8, so it already fails to be read
        for contents in [b"{not json".as_slice(), b"\xff"] {
            let dir = temp_dir();
            let path = dir.join("discloud.json");
            std::fs::write(&path, contents).unwrap();

            assert!(load_settings(&path).await.token.is_none());

            let backup = std::fs::read_dir(&dir)
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path();
            assert!(backup.to_string_lossy().contains(".corrupt-"));
            assert_eq!(mode(&backup), OWNER_ONLY);
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
}
