use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::discloud::Token;
use crate::storage::files::{load_json, path_beside_tunnels, save_json};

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
    path_beside_tunnels("DISCLOUD_SETTINGS_PATH", "discloud.json")
}

/// Load the settings, starting empty if there is no usable file.
pub async fn load_settings(path: &Path) -> Settings {
    load_json(path).await
}

/// Atomically persist the settings in a file only the owner can read.
pub async fn save_settings(path: &Path, settings: &Settings) -> Result<(), String> {
    save_json(path, settings).await
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;
    use crate::storage::files::with_suffix;

    const OWNER_ONLY: u32 = 0o600;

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
