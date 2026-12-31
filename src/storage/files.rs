use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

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
