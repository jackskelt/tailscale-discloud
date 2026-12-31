use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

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

// Write aside and rename so a crash cannot leave a truncated file
pub(crate) async fn write_atomic(path: &Path, contents: &str) -> Result<(), String> {
    let temp = with_suffix(path, ".tmp");
    tokio::fs::write(&temp, contents)
        .await
        .map_err(|e| format!("Failed to write {}: {e}", temp.display()))?;
    tokio::fs::rename(&temp, path)
        .await
        .map_err(|e| format!("Failed to replace {}: {e}", path.display()))
}

// Keeps the unreadable file around, otherwise the next save would overwrite it
pub(crate) async fn back_up_invalid(path: &Path) -> Option<PathBuf> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    let backup = with_suffix(path, &format!(".corrupt-{timestamp}"));

    match tokio::fs::rename(path, &backup).await {
        Ok(()) => {
            tracing::warn!(backup = %backup.display(), "Invalid file backed up");
            Some(backup)
        }
        Err(e) => {
            tracing::error!(path = %path.display(), error = %e, "Failed to back up invalid file");
            None
        }
    }
}

pub(crate) fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}
