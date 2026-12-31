use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::storage::files::{back_up_invalid, path_beside_tunnels, write_atomic};
use crate::templates::Template;

/// `TEMPLATES_PATH`, or `templates.json` next to the tunnels file.
pub fn templates_path() -> PathBuf {
    path_beside_tunnels("TEMPLATES_PATH", "templates.json")
}

/// Load the templates, starting empty if there is no usable file.
pub async fn load_templates(path: &Path) -> Vec<Template> {
    match tokio::fs::read_to_string(path).await {
        Ok(contents) => match serde_json::from_str(&contents) {
            Ok(templates) => return templates,
            // The serde message can quote file values, such as template names
            Err(e) => {
                tracing::error!(path = %path.display(), line = e.line(), column = e.column(), "Invalid templates file")
            }
        },
        Err(e) if e.kind() == ErrorKind::NotFound => return Vec::new(),
        Err(e) => {
            tracing::error!(path = %path.display(), error = %e, "Could not read templates file")
        }
    }

    back_up_invalid(path).await;
    Vec::new()
}

pub async fn save_templates(path: &Path, templates: &[Template]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(templates)
        .map_err(|e| format!("JSON serialization error: {e}"))?;
    write_atomic(path, &json).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("templates-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[tokio::test]
    async fn backs_up_an_unusable_file() {
        // The second one is not UTF-8, so it already fails to be read
        for contents in [b"{not json".as_slice(), b"\xff"] {
            let dir = temp_dir();
            let path = dir.join("templates.json");
            std::fs::write(&path, contents).unwrap();

            assert!(load_templates(&path).await.is_empty());

            let backup = std::fs::read_dir(&dir)
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path();
            assert!(backup.to_string_lossy().contains(".corrupt-"));
            assert_eq!(std::fs::read(backup).unwrap(), contents);
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
}
