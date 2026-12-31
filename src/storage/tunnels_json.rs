use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::tunnels::Tunnel;

fn tunnels_path() -> PathBuf {
    std::env::var_os("TUNNELS_PATH")
        .unwrap_or_else(|| "./tunnels.json".into())
        .into()
}

/// Load the persisted tunnels, starting empty if there is no usable file.
pub async fn load_tunnels() -> Vec<Tunnel> {
    load_from(&tunnels_path()).await
}

/// Persist the current tunnel list to disk.
pub async fn save_tunnels(tunnels: &[Tunnel]) -> Result<(), String> {
    save_to(&tunnels_path(), tunnels).await
}

async fn load_from(path: &Path) -> Vec<Tunnel> {
    tracing::debug!(path = %path.display(), "Loading persisted tunnels from disk");

    let contents = match tokio::fs::read_to_string(path).await {
        Ok(contents) => contents,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            tracing::debug!(path = %path.display(), "No tunnels file yet; starting with empty list");
            return Vec::new();
        }
        Err(e) => {
            tracing::error!(path = %path.display(), error = %e, "Could not read tunnels file");
            return Vec::new();
        }
    };

    match serde_json::from_str::<Vec<Tunnel>>(&contents) {
        Ok(tunnels) => {
            tracing::debug!(count = tunnels.len(), "Loaded tunnels from disk");
            tunnels
        }
        Err(e) => {
            tracing::error!(path = %path.display(), error = %e, "Invalid tunnels file");
            back_up_invalid(path).await;
            Vec::new()
        }
    }
}

// Keeps the unreadable file around, otherwise the next save would overwrite it
async fn back_up_invalid(path: &Path) {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    let backup = with_suffix(path, &format!(".corrupt-{timestamp}"));

    match tokio::fs::rename(path, &backup).await {
        Ok(()) => tracing::warn!(backup = %backup.display(), "Invalid tunnels file backed up"),
        Err(e) => tracing::error!(error = %e, "Failed to back up invalid tunnels file"),
    }
}

async fn save_to(path: &Path, tunnels: &[Tunnel]) -> Result<(), String> {
    tracing::debug!(path = %path.display(), count = tunnels.len(), "Saving tunnels to disk");

    let json = serde_json::to_string_pretty(tunnels)
        .map_err(|e| format!("JSON serialization error: {e}"))?;

    // Write aside and rename so a crash cannot leave a truncated file
    let temp = with_suffix(path, ".tmp");
    tokio::fs::write(&temp, json)
        .await
        .map_err(|e| format!("Failed to write {}: {e}", temp.display()))?;
    tokio::fs::rename(&temp, path)
        .await
        .map_err(|e| format!("Failed to replace {}: {e}", path.display()))
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tunnels-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn tunnel() -> Tunnel {
        Tunnel {
            id: "id".into(),
            name: "db".into(),
            local_port: 5432,
            target_host: "postgres".into(),
            target_port: 5432,
            enabled: true,
            pid: None,
            warning_id: None,
        }
    }

    #[tokio::test]
    async fn saves_and_loads_without_leaving_temp_files() {
        let dir = temp_dir();
        let path = dir.join("tunnels.json");

        save_to(&path, &[tunnel()]).await.unwrap();

        assert_eq!(load_from(&path).await[0].name, "db");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn backs_up_an_invalid_file() {
        let dir = temp_dir();
        let path = dir.join("tunnels.json");
        std::fs::write(&path, "{not json").unwrap();

        assert!(load_from(&path).await.is_empty());

        let backup = std::fs::read_dir(&dir)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert!(backup.to_string_lossy().contains(".corrupt-"));
        assert_eq!(std::fs::read_to_string(backup).unwrap(), "{not json");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
