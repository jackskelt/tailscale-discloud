use std::fs::Permissions;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde::Serialize;
use tokio::io::AsyncWriteExt;

const OWNER_ONLY: u32 = 0o600;

/// The path in `variable`, or `file_name` next to the tunnels file.
pub(crate) fn path_beside_tunnels(variable: &str, file_name: &str) -> PathBuf {
    if let Some(path) =
        std::env::var_os(variable).filter(|path| !path.to_string_lossy().trim().is_empty())
    {
        return path.into();
    }
    let tunnels = std::env::var_os("TUNNELS_PATH").unwrap_or_else(|| "./tunnels.json".into());
    Path::new(&tunnels).with_file_name(file_name)
}

/// Load `path`, starting empty if there is no usable file.
pub(crate) async fn load_json<T: DeserializeOwned + Default>(path: &Path) -> T {
    match tokio::fs::read_to_string(path).await {
        Ok(contents) => match serde_json::from_str(&contents) {
            Ok(value) => return value,
            // The serde message can quote file values, which may include the token
            Err(e) => {
                tracing::error!(path = %path.display(), line = e.line(), column = e.column(), "Invalid file")
            }
        },
        Err(e) if e.kind() == ErrorKind::NotFound => {
            tracing::debug!(path = %path.display(), "No file yet; starting empty");
            return T::default();
        }
        Err(e) => tracing::error!(path = %path.display(), error = %e, "Could not read file"),
    }

    back_up_invalid(path).await;
    T::default()
}

/// Atomically persist `value` in a file only the owner can read.
pub(crate) async fn save_json<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), String> {
    let json = serde_json::to_string_pretty(value)
        .map_err(|e| format!("JSON serialization error: {e}"))?;
    write_atomic(path, json.as_bytes()).await
}

// Write aside and rename so a crash cannot leave a truncated file
async fn write_atomic(path: &Path, contents: &[u8]) -> Result<(), String> {
    let temp = with_suffix(path, ".tmp");
    write_private(&temp, contents)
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

// Keeps the unreadable file around, otherwise the next save would overwrite it
async fn back_up_invalid(path: &Path) {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    let backup = with_suffix(path, &format!(".corrupt-{timestamp}"));

    if let Err(e) = tokio::fs::rename(path, &backup).await {
        tracing::error!(path = %path.display(), error = %e, "Failed to back up invalid file");
        return;
    }
    tracing::warn!(backup = %backup.display(), "Invalid file backed up");
    if let Err(e) = tokio::fs::set_permissions(&backup, Permissions::from_mode(OWNER_ONLY)).await {
        tracing::warn!(error = %e, "Failed to restrict the backup");
    }
}

pub(crate) fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}
