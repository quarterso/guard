//! Finding the files to check: which extensions, which folders to skip, how a path is printed,
//! and a small glob matcher for the config's include and exclude.
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Python,
    JavaScript,
    TypeScript,
    Tsx,
}

const SKIP_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    ".venv",
    "venv",
    "dist",
    "build",
    "__pycache__",
];

fn lang_of(ext: &str) -> Option<Lang> {
    match ext {
        "py" => Some(Lang::Python),
        "js" | "mjs" | "cjs" | "jsx" => Some(Lang::JavaScript),
        "ts" | "mts" | "cts" => Some(Lang::TypeScript),
        "tsx" => Some(Lang::Tsx),
        _ => None,
    }
}

pub struct Target {
    /// Path as printed: relative to the current folder, `/` separators, no leading `./`.
    pub display: String,
    pub abs: PathBuf,
    pub lang: Lang,
}

/// Normalise a path for display: forward slashes, no leading `./`.
fn display_of(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    s.strip_prefix("./").unwrap_or(&s).to_string()
}

/// Collect the source files under one argument path. A file is taken as given; a directory is
/// walked, skipping the skip-list folders. Returns an error string if the path does not exist.
pub fn collect(arg: &str, out: &mut Vec<Target>) -> Result<(), String> {
    let root = Path::new(arg);
    if !root.exists() {
        return Err(format!("path not found: {arg}"));
    }
    if root.is_file() {
        if let Some(lang) = root.extension().and_then(|e| e.to_str()).and_then(lang_of) {
            out.push(Target {
                display: display_of(root),
                abs: root.to_path_buf(),
                lang,
            });
        }
        return Ok(());
    }
    walk(root, out);
    Ok(())
}

fn walk(dir: &Path, out: &mut Vec<Target>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if SKIP_DIRS.contains(&name) {
                continue;
            }
            walk(&path, out);
        } else if let Some(lang) = path.extension().and_then(|e| e.to_str()).and_then(lang_of) {
            out.push(Target {
                display: display_of(&path),
                abs: path,
                lang,
            });
        }
    }
}

/// Match a glob against a display path. Supports `**` (any run, slashes included), `*` (any run
/// without a slash) and `?` (one non-slash character); other characters are literal.
pub fn glob_match(pattern: &str, text: &str) -> bool {
    glob(pattern.as_bytes(), text.as_bytes())
}

fn glob(p: &[u8], t: &[u8]) -> bool {
    if p.is_empty() {
        return t.is_empty();
    }
    if p[0] == b'*' {
        if p.len() >= 2 && p[1] == b'*' {
            // `**` matches any run, slashes included.
            let rest = &p[2..];
            let rest = rest.strip_prefix(b"/").unwrap_or(rest);
            if glob(rest, t) {
                return true;
            }
            return !t.is_empty() && glob(p, &t[1..]);
        }
        // `*` matches any run that is not a slash.
        if glob(&p[1..], t) {
            return true;
        }
        return !t.is_empty() && t[0] != b'/' && glob(p, &t[1..]);
    }
    if p[0] == b'?' {
        return !t.is_empty() && t[0] != b'/' && glob(&p[1..], &t[1..]);
    }
    !t.is_empty() && p[0] == t[0] && glob(&p[1..], &t[1..])
}
