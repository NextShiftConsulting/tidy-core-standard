// SPDX-License-Identifier: Apache-2.0
//! `tidy-core` — engine crate for the `tidy-core-standard` cookbook.
//!
//! Pure local utilities: read files, walk directories, hash bytes,
//! parse JSON/TOML. **No network, no credentials, no subprocess, no
//! environment reads** — the cookbook is safe to install and run
//! anywhere with nothing configured.

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Domain tag — disambiguates same-named recipes across cookbooks.
pub const DOMAIN: &str = "core";

/// Every environment variable this cookbook reads. Empty by design:
/// the digest cookbook proves the harness end-to-end with nothing
/// configured.
pub const ENV_VARS: &[&str] = &[];

/// The shared probe contract. `tidy-check-core` emits this so the
/// caller knows the install answered.
pub const PROBE_CONTRACT: &str = "prove-credential-name-identity";

/// `<program>/<problem>` errors; the group names come from the
/// TidyAgents glossary §6.
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    /// `tidy-core/not_found` — Fix the input.
    #[error("no such path: {0}")]
    NotFound(PathBuf),
    /// `tidy-core/not_a_file` — Fix the input.
    #[error("not a regular file: {0}")]
    NotAFile(PathBuf),
    /// `tidy-core/io` — Try again later.
    #[error("I/O on {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    /// `tidy-core/parse` — Fix the input.
    #[error("invalid {format} in {path}: {message}")]
    Parse {
        format: &'static str,
        path: PathBuf,
        message: String,
    },
}

impl CoreError {
    /// Error code in the `<program>/<problem>` namespace.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotFound(_) => "tidy-core/not_found",
            Self::NotAFile(_) => "tidy-core/not_a_file",
            Self::Io { .. } => "tidy-core/io",
            Self::Parse { .. } => "tidy-core/parse",
        }
    }

    /// The glossary §6 next-action group.
    pub fn group(&self) -> &'static str {
        match self {
            Self::NotFound(_) | Self::NotAFile(_) | Self::Parse { .. } => "fix_the_input",
            Self::Io { .. } => "try_again_later",
        }
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn read_bytes(path: &Path) -> Result<Vec<u8>, CoreError> {
    if !path.exists() {
        return Err(CoreError::NotFound(path.to_path_buf()));
    }
    if !path.is_file() {
        return Err(CoreError::NotAFile(path.to_path_buf()));
    }
    std::fs::read(path).map_err(|source| CoreError::Io {
        path: path.to_path_buf(),
        source,
    })
}

#[derive(Serialize)]
pub struct FileEntry {
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

/// Recursively list regular files under `dir`, sorted by path.
/// Skips `.git` and anything unreadable is reported as an error.
pub fn list_files(dir: &Path) -> Result<Vec<FileEntry>, CoreError> {
    if !dir.is_dir() {
        return Err(CoreError::NotFound(dir.to_path_buf()));
    }
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let rd = std::fs::read_dir(&d).map_err(|source| CoreError::Io {
            path: d.clone(),
            source,
        })?;
        for entry in rd {
            let entry = entry.map_err(|source| CoreError::Io {
                path: d.clone(),
                source,
            })?;
            let p = entry.path();
            if p.is_dir() {
                if p.file_name().is_some_and(|n| n == ".git") {
                    continue;
                }
                stack.push(p);
            } else if p.is_file() {
                let bytes = read_bytes(&p)?;
                out.push(FileEntry {
                    path: p.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/"),
                    size: bytes.len() as u64,
                    sha256: sha256_hex(&bytes),
                });
            }
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

/// Loose content classification — enough for `inspect`, not a mime DB.
pub fn classify_bytes(bytes: &[u8]) -> &'static str {
    if bytes.is_empty() {
        return "empty";
    }
    if bytes.contains(&0) {
        return "binary";
    }
    if std::str::from_utf8(bytes).is_ok() {
        "text"
    } else {
        "binary"
    }
}

#[derive(Serialize)]
pub struct FileInspection {
    pub path: String,
    pub size: u64,
    pub sha256: String,
    pub kind: String,
}

pub fn inspect_file(path: &Path) -> Result<FileInspection, CoreError> {
    let bytes = read_bytes(path)?;
    Ok(FileInspection {
        path: path
            .to_string_lossy()
            .replace(std::path::MAIN_SEPARATOR, "/"),
        size: bytes.len() as u64,
        sha256: sha256_hex(&bytes),
        kind: classify_bytes(&bytes).to_string(),
    })
}

#[derive(Serialize)]
pub struct TextMeasure {
    pub bytes: usize,
    pub chars: usize,
    pub words: usize,
    pub lines: usize,
    pub sha256: String,
}

pub fn measure_text(bytes: &[u8]) -> TextMeasure {
    let text = String::from_utf8_lossy(bytes);
    TextMeasure {
        bytes: bytes.len(),
        chars: text.chars().count(),
        words: text.split_whitespace().count(),
        lines: text.lines().count(),
        sha256: sha256_hex(bytes),
    }
}

/// Parse JSON text; returns the top-level type name on success.
pub fn check_json(text: &str, path: &Path) -> Result<&'static str, CoreError> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|e| CoreError::Parse {
        format: "JSON",
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    Ok(match v {
        serde_json::Value::Null => "null",
        serde_json::Value::Bool(_) => "bool",
        serde_json::Value::Number(_) => "number",
        serde_json::Value::String(_) => "string",
        serde_json::Value::Array(_) => "array",
        serde_json::Value::Object(_) => "object",
    })
}

/// Parse TOML text; returns "table" on success.
pub fn check_toml(text: &str, path: &Path) -> Result<&'static str, CoreError> {
    text.parse::<toml::Table>().map_err(|e| CoreError::Parse {
        format: "TOML",
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    Ok("table")
}

#[derive(Serialize)]
pub struct OutcomeEntry {
    pub code: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Parse an `outcomes.toml`: `[[outcomes]] code=… group=… message=…`.
pub fn list_outcomes(path: &Path) -> Result<Vec<OutcomeEntry>, CoreError> {
    let bytes = read_bytes(path)?;
    let text = String::from_utf8_lossy(&bytes);
    let table: toml::Table = text.parse::<toml::Table>().map_err(|e| CoreError::Parse {
        format: "TOML",
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    let mut out = Vec::new();
    if let Some(toml::Value::Array(items)) = table.get("outcomes") {
        for item in items {
            if let Some(t) = item.as_table() {
                out.push(OutcomeEntry {
                    code: t
                        .get("code")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    group: t.get("group").and_then(|v| v.as_str()).map(String::from),
                    message: t.get("message").and_then(|v| v.as_str()).map(String::from),
                });
            }
        }
    }
    Ok(out)
}

#[derive(Serialize)]
pub struct DistroCookbook {
    pub repo: String,
    pub version: String,
    pub recipes: Vec<String>,
}

#[derive(Serialize)]
pub struct DistroInspection {
    pub name: String,
    pub description: String,
    pub cookbooks: Vec<DistroCookbook>,
}

/// Parse a distro manifest (`distros/<name>.toml` shape).
pub fn inspect_distro(path: &Path) -> Result<DistroInspection, CoreError> {
    let bytes = read_bytes(path)?;
    let text = String::from_utf8_lossy(&bytes);
    let table: toml::Table = text.parse::<toml::Table>().map_err(|e| CoreError::Parse {
        format: "TOML",
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    let cookbooks = table
        .get("cookbooks")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|c| c.as_table())
                .map(|t| DistroCookbook {
                    repo: t.get("repo").and_then(|v| v.as_str()).unwrap_or("").into(),
                    version: t
                        .get("version")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .into(),
                    recipes: t
                        .get("recipes")
                        .and_then(|v| v.as_array())
                        .map(|r| {
                            r.iter()
                                .filter_map(|v| v.as_str().map(String::from))
                                .collect()
                        })
                        .unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(DistroInspection {
        name: table
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .into(),
        description: table
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .into(),
        cookbooks,
    })
}

#[derive(Serialize)]
pub struct CorpusSeal {
    pub files: usize,
    pub digest: String,
}

/// Digest-of-digests over a directory — the corpus-seal pattern.
/// `digest = sha256("path\0file_sha256\n" sorted)`.
pub fn seal_corpus(dir: &Path) -> Result<CorpusSeal, CoreError> {
    let files = list_files(dir)?;
    let mut h = Sha256::new();
    for f in &files {
        h.update(f.path.as_bytes());
        h.update([0]);
        h.update(f.sha256.as_bytes());
        h.update(b"\n");
    }
    Ok(CorpusSeal {
        files: files.len(),
        digest: format!("{:x}", h.finalize()),
    })
}
