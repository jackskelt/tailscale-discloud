//! Records what the binary was built from, for problem reports. Nothing here may fail the build.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    for path in ["build.rs", "Cargo.toml", "Cargo.lock", "src", "web/src"] {
        rerun_if_changed(Path::new(path));
    }
    println!("cargo:rerun-if-env-changed=BUILD_COMMIT");

    let commit = std::env::var("BUILD_COMMIT")
        .ok()
        .and_then(|value| usable(&value))
        .or_else(git_commit);
    if let Some(commit) = commit {
        println!("cargo:rustc-env=BUILD_COMMIT={commit}");
    } else {
        println!("cargo:rustc-env=BUILD_COMMIT=unknown");
    }
    let target = std::env::var("TARGET").unwrap_or_else(|_| "unknown".into());
    println!("cargo:rustc-env=BUILD_TARGET={target}");
}

// Cargo would run the script on every build if a watched path did not exist
fn rerun_if_changed(path: &Path) {
    if path.exists() {
        println!("cargo:rerun-if-changed={}", path.display());
    }
}

fn usable(value: &str) -> Option<String> {
    let value = value.trim();
    let allowed = |c: char| c.is_ascii_alphanumeric() || "._+-".contains(c);
    (!value.is_empty() && value.len() <= 64 && value.chars().all(allowed))
        .then(|| value.to_string())
}

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("--no-optional-locks")
        .args(args)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn git_commit() -> Option<String> {
    // A source archive unpacked inside some other repository must not take that one's commit
    let root = PathBuf::from(git(&["rev-parse", "--show-toplevel"])?);
    let here = std::env::var_os("CARGO_MANIFEST_DIR")?;
    if root.canonicalize().ok()? != Path::new(&here).canonicalize().ok()? {
        return None;
    }
    for name in ["HEAD", "index", "refs", "packed-refs"] {
        if let Some(path) = git(&["rev-parse", "--git-path", name]) {
            rerun_if_changed(Path::new(&path));
        }
    }
    let commit = usable(&git(&["rev-parse", "HEAD"])?)?;
    let dirty = !git(&["status", "--porcelain"])?.is_empty();
    Some(if dirty {
        format!("{commit}-dirty")
    } else {
        commit
    })
}
