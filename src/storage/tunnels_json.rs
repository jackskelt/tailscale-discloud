use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::storage::files::{back_up_invalid, write_atomic};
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

    match tokio::fs::read_to_string(path).await {
        Ok(contents) => match serde_json::from_str::<Vec<Tunnel>>(&contents) {
            Ok(tunnels) => {
                tracing::debug!(count = tunnels.len(), "Loaded tunnels from disk");
                return tunnels;
            }
            Err(e) => {
                tracing::error!(path = %path.display(), error = %e, "Invalid tunnels file")
            }
        },
        Err(e) if e.kind() == ErrorKind::NotFound => {
            tracing::debug!(path = %path.display(), "No tunnels file yet; starting with empty list");
            return Vec::new();
        }
        Err(e) => {
            tracing::error!(path = %path.display(), error = %e, "Could not read tunnels file")
        }
    }

    back_up_invalid(path).await;
    Vec::new()
}

async fn save_to(path: &Path, tunnels: &[Tunnel]) -> Result<(), String> {
    tracing::debug!(path = %path.display(), count = tunnels.len(), "Saving tunnels to disk");

    let json = serde_json::to_string_pretty(tunnels)
        .map_err(|e| format!("JSON serialization error: {e}"))?;

    write_atomic(path, &json).await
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
            warning_id: None,
            service: None,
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
    async fn loads_a_file_written_without_services() {
        let dir = temp_dir();
        let path = dir.join("tunnels.json");
        std::fs::write(
            &path,
            r#"[{"id":"id","name":"db","local_port":5432,"target_host":"postgres","target_port":5432,"enabled":true}]"#,
        )
        .unwrap();

        assert_eq!(load_from(&path).await[0].service, None);

        let mut with_service = tunnel();
        with_service.service = Some("postgresql".into());
        save_to(&path, &[with_service]).await.unwrap();
        assert_eq!(
            load_from(&path).await[0].service.as_deref(),
            Some("postgresql")
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn loads_texts_longer_than_the_current_limits() {
        let dir = temp_dir();
        let path = dir.join("tunnels.json");
        let mut long = tunnel();
        long.name = "line\n".repeat(1000);
        long.target_host = "h".repeat(1000);
        std::fs::write(&path, serde_json::to_string(&[&long]).unwrap()).unwrap();

        assert_eq!(load_from(&path).await, [long]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn backs_up_a_file_that_cannot_be_read() {
        let dir = temp_dir();
        let path = dir.join("tunnels.json");
        std::fs::write(&path, b"\xff").unwrap();

        assert!(load_from(&path).await.is_empty());

        assert!(!path.exists());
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
