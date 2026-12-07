use std::path::{Path, PathBuf};
use std::sync::OnceLock;

fn env_dir(var: &str) -> PathBuf {
    std::env::var_os(var).map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}

fn home() -> Option<PathBuf> {
    std::env::var_os("ADX_HOME").map(PathBuf::from)
}

fn copy_missing(source: &Path, destination: &Path) {
    let Ok(entries) = std::fs::read_dir(source) else { return };
    let _ = std::fs::create_dir_all(destination);
    for entry in entries.flatten() {
        let from = entry.path();
        let to = destination.join(entry.file_name());
        if from.is_dir() {
            copy_missing(&from, &to);
        } else if !to.exists() {
            let _ = std::fs::copy(&from, &to);
        }
    }
}

fn profile_dir(base: &Path) -> PathBuf {
    let current = base.join("ADX");
    let legacy = base.join("Void");
    if legacy.exists() {
        if !current.exists() && std::fs::rename(&legacy, &current).is_err() {
            return legacy;
        }
        if current.exists() && legacy.exists() {
            // Preserve the old folder as a backup; only fill missing files.
            copy_missing(&legacy, &current);
        }
    }
    current
}

pub fn roaming() -> PathBuf {
    if let Some(h) = home() { return h.join("roaming"); }
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| profile_dir(&env_dir("APPDATA"))).clone()
}

pub fn local() -> PathBuf {
    if let Some(h) = home() { return h.join("local"); }
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| profile_dir(&env_dir("LOCALAPPDATA"))).clone()
}

pub fn install_dir() -> PathBuf { env_dir("LOCALAPPDATA").join("Programs").join("ADX") }
pub fn exe() -> PathBuf { std::env::current_exe().unwrap_or_else(|_| PathBuf::from("adx.exe")) }
pub fn favicons() -> PathBuf { local().join("favs") }

pub fn is_installed_copy() -> bool {
    let exe = exe();
    let dir = install_dir();
    match (exe.parent().and_then(|p| p.canonicalize().ok()), dir.canonicalize().ok()) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}
