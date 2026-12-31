use std::path::{Path, PathBuf};

use crate::storage::files::{load_json, path_beside_tunnels, save_json};
use crate::templates::Template;

/// `TEMPLATES_PATH`, or `templates.json` next to the tunnels file.
pub fn templates_path() -> PathBuf {
    path_beside_tunnels("TEMPLATES_PATH", "templates.json")
}

/// Load the templates, starting empty if there is no usable file.
pub async fn load_templates(path: &Path) -> Vec<Template> {
    load_json(path).await
}

pub async fn save_templates(path: &Path, templates: &[Template]) -> Result<(), String> {
    save_json(path, templates).await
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
