//! What this panel is made of, so that a problem report can tell a modified build from a release.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use serde::Serialize;
use sha2::{Digest, Sha256};
use tokio::sync::OnceCell;

/// The directory the panel is served from, relative to the working directory.
pub const PUBLIC_DIR: &str = "./public/";

/// What the panel is made of. Anything else in the directory, such as a file left over from an
/// older version by an in-place update, does not change the hash.
const PANEL_FILES: &[&str] = &[
    "app.js",
    "fonts/inter-latin-ext-wght-normal.woff2",
    "fonts/inter-latin-wght-normal.woff2",
    "fonts/jetbrains-mono-latin-ext-wght-normal.woff2",
    "fonts/jetbrains-mono-latin-wght-normal.woff2",
    "i18n/de.json",
    "i18n/en.json",
    "i18n/es.json",
    "i18n/fr.json",
    "i18n/index.json",
    "i18n/ja.json",
    "i18n/pt-BR.json",
    "icon.webp",
    "index.html",
    "style.css",
    "templates.json",
];

const UNKNOWN: &str = "unknown";

#[derive(Debug, Clone, Serialize)]
pub struct BuildInfo {
    /// Git commit, ending in `-dirty` when the tree had uncommitted changes.
    pub commit: &'static str,
    pub executable_sha256: String,
    /// SHA-256 of the `sha256sum` listing of the panel files, sorted by path.
    pub public_sha256: String,
    pub target: String,
}

pub async fn build_info() -> BuildInfo {
    static EXECUTABLE: OnceCell<String> = OnceCell::const_new();
    let executable_sha256 = EXECUTABLE
        .get_or_init(|| blocking(hash_executable))
        .await
        .clone();
    // Hashed every time, since the files can be replaced while the panel runs
    let public_sha256 = blocking(|| hash_files(Path::new(PUBLIC_DIR), PANEL_FILES)).await;
    BuildInfo {
        commit: env!("BUILD_COMMIT"),
        executable_sha256,
        public_sha256,
        target: env!("BUILD_TARGET").to_string(),
    }
}

async fn blocking(hash: impl FnOnce() -> io::Result<String> + Send + 'static) -> String {
    match tokio::task::spawn_blocking(hash).await {
        Ok(Ok(hash)) => hash,
        Ok(Err(error)) => {
            tracing::warn!(error = %error, "Could not hash the build");
            UNKNOWN.to_string()
        }
        Err(_) => UNKNOWN.to_string(),
    }
}

fn hash_executable() -> io::Result<String> {
    // On Linux this is the running file even after another one took its path
    let file = File::open("/proc/self/exe").or_else(|_| File::open(std::env::current_exe()?))?;
    hash_reader(file)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn hash_reader(mut reader: impl Read) -> io::Result<String> {
    let mut hasher = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    loop {
        match reader.read(&mut buffer)? {
            0 => return Ok(hex(&hasher.finalize())),
            read => hasher.update(&buffer[..read]),
        }
    }
}

/// The same as `find . -type f | LC_ALL=C sort | xargs sha256sum | sha256sum` run in a `root`
/// holding only `names`, which must be sorted. A missing file is left out of the listing.
fn hash_files(root: &Path, names: &[&str]) -> io::Result<String> {
    let mut listing = String::new();
    for name in names {
        match File::open(root.join(name)) {
            Ok(file) => listing.push_str(&format!("{}  ./{name}\n", hash_reader(file)?)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    hash_reader(listing.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files_under(directory: &Path, root: &Path, names: &mut Vec<String>) {
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files_under(&path, root, names);
            } else {
                let name = path.strip_prefix(root).unwrap();
                names.push(name.to_string_lossy().into_owned());
            }
        }
    }

    // Worked out from the sources, since the tests also run without a built panel
    #[test]
    fn the_list_names_every_panel_file() {
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        let mut names = ["app.js", "index.html", "style.css"]
            .map(str::to_string)
            .to_vec();
        let copied = web.join("static");
        files_under(&copied, &copied, &mut names);
        let styles = std::fs::read_to_string(web.join("src/app.css")).unwrap();
        for font in styles.split('"').filter(|text| text.ends_with(".woff2")) {
            names.push(format!("fonts/{}", font.rsplit('/').next().unwrap()));
        }
        names.sort();

        assert_eq!(names, PANEL_FILES);
    }

    #[test]
    fn hashes_the_listed_files_like_sha256sum() {
        let root = std::env::temp_dir().join(format!("build-info-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("fonts")).unwrap();
        std::fs::write(root.join("style.css"), "b").unwrap();
        std::fs::write(root.join("app.js"), "abc").unwrap();
        std::fs::write(root.join("fonts/a.woff2"), "").unwrap();
        std::fs::write(root.join("left-over.json"), "x").unwrap();

        let hash = hash_files(&root, &["app.js", "fonts/a.woff2", "gone.js", "style.css"]);
        std::fs::remove_dir_all(&root).unwrap();

        assert_eq!(
            hash.unwrap(),
            "a2307406dad454748147c9648d82257c816e6e8b036d0a140b98c145288f8b46"
        );
    }

    #[tokio::test]
    async fn describes_the_running_build() {
        let info = build_info().await;

        assert_eq!(info.executable_sha256.len(), 64);
        assert!(info
            .executable_sha256
            .chars()
            .all(|c| c.is_ascii_hexdigit()));
        assert!(!info.commit.is_empty() && !info.target.is_empty());
    }
}
