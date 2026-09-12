use std::env;
use std::path::{Path, PathBuf};

const EMBEDDED: &[(&str, &str)] = &[
    ("Prelude.HC", include_str!("../prelude/Prelude.HC")),
    ("String.HC", include_str!("../prelude/String.HC")),
    ("List.HC", include_str!("../prelude/List.HC")),
    ("Hash.HC", include_str!("../prelude/Hash.HC")),
    ("Files.HC", include_str!("../prelude/Files.HC")),
];

/// A resolved `#include` — a real file, or a prelude file baked into the binary.
pub enum IncludeSrc {
    Path(PathBuf),
    Embedded {
        name: &'static str,
        src: &'static str,
    },
}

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
        let base = PathBuf::from(home).join(".local/share/holyp");
        out.push(base.join("prelude"));
        out.push(base);
    }
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
    {
        out.push(dir.join("prelude"));
        out.push(dir.join("../prelude"));
        out.push(dir.join("share/holyp"));
        out.push(dir.join("../share/holyp"));
        out.push(PathBuf::from("/usr/share/holyp"));
    } else {
        out.push(PathBuf::from("/usr/share/holyp"));
    }
    if let Ok(manifest) = env::var("CARGO_MANIFEST_DIR") {
        out.push(PathBuf::from(manifest).join("prelude"));
    }
    out.push(PathBuf::from("prelude"));
    out
}

pub fn embedded(name: &str) -> Option<(&'static str, &'static str)> {
    let base = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(name);
    EMBEDDED.iter().copied().find(|(n, _)| *n == base)
}

pub fn resolve_include(from_dir: &Path, inc: &str) -> Option<IncludeSrc> {
    let raw = Path::new(inc);
    if raw.is_absolute() && raw.is_file() {
        return Some(IncludeSrc::Path(raw.to_path_buf()));
    }
    let next_to = from_dir.join(raw);
    if next_to.is_file() {
        return Some(IncludeSrc::Path(next_to));
    }
    for dir in include_search_paths() {
        let c = dir.join(raw);
        if c.is_file() {
            return Some(IncludeSrc::Path(c));
        }
        if let Some(name) = raw.file_name() {
            let c = dir.join(name);
            if c.is_file() {
                return Some(IncludeSrc::Path(c));
            }
        }
    }
    embedded(inc).map(|(name, src)| IncludeSrc::Embedded { name, src })
}
