use std::env;
use std::path::{Path, PathBuf};

/// Directories searched for `#include` after the including file's directory.
pub fn include_search_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(v) = env::var_os("HOLYP_PATH") {
        out.extend(env::split_paths(&v));
    }
    if let Ok(xdg) = env::var("XDG_DATA_HOME") {
        out.push(PathBuf::from(xdg).join("holyp"));
    }
    if let Some(home) = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")) {
        out.push(PathBuf::from(home).join(".local/share/holyp"));
    }
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
    {
        out.push(dir.join("prelude"));
        out.push(dir.join("../prelude"));
        out.push(dir.join("share/holyp"));
    }
    if let Ok(manifest) = env::var("CARGO_MANIFEST_DIR") {
        out.push(PathBuf::from(manifest).join("prelude"));
    }
    out.push(PathBuf::from("prelude"));
    out
}

pub fn resolve_include(from_dir: &Path, inc: &str) -> Option<PathBuf> {
    let raw = Path::new(inc);
    if raw.is_absolute() && raw.is_file() {
        return Some(raw.to_path_buf());
    }
    let next_to = from_dir.join(raw);
    if next_to.is_file() {
        return Some(next_to);
    }
    for dir in include_search_paths() {
        let c = dir.join(raw);
        if c.is_file() {
            return Some(c);
        }
        if let Some(name) = raw.file_name() {
            let c = dir.join(name);
            if c.is_file() {
                return Some(c);
            }
        }
    }
    None
}
