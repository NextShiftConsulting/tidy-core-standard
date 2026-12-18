// SPDX-License-Identifier: Apache-2.0
//! `tidy` — the umbrella binary.
//!
//! `tidy` with no arguments lists every `tidy-*` binary on PATH and
//! runs each `tidy-check-*` probe to report domain readiness.
//! `tidy <cmd> [args…]` runs the `tidy-<cmd>` binary, forwarding
//! arguments, I/O and exit code — the same shape as `git <cmd>`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

/// Directories on PATH, in order.
fn path_dirs() -> Vec<PathBuf> {
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default()
}

/// Every `tidy-*` executable on PATH, deduped by name.
/// Returns (recipe-name-without-prefix, binary-name, path).
fn installed() -> Vec<(String, String, PathBuf)> {
    let mut seen: BTreeMap<String, PathBuf> = BTreeMap::new();
    for dir in path_dirs() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            // Accept extensionless executables and .exe; skip tidy-foo.txt.
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
            if !(ext.is_empty() || ext.eq_ignore_ascii_case("exe")) {
                continue;
            }
            let Some(stem) = p.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if stem == "tidy" || !stem.starts_with("tidy-") {
                continue;
            }
            seen.entry(stem.to_string()).or_insert(p);
        }
    }
    seen.into_iter()
        .map(|(stem, p)| {
            let short = stem.strip_prefix("tidy-").unwrap_or(&stem).to_string();
            (short, stem, p)
        })
        .collect()
}

/// Whether a declared env var is set — presence only, never its value.
fn env_set(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|v| !v.is_empty())
}

/// What a `tidy-check-*` binary turned out to be.
enum Probe {
    /// Emitted contract JSON — a domain probe. Carry what it declared.
    Domain {
        bin: String,
        domain: String,
        env: Vec<String>,
        failed: Option<String>,
    },
    /// A recipe that happens to be named `tidy-check-<object>`.
    Recipe,
}

/// Run a `tidy-check-*` candidate and classify it. A domain probe
/// either prints contract JSON on stdout or fails with a typed
/// `<program>/<problem> <group>:` error on stderr. Anything else —
/// clap usage errors, plain output — is an ordinary recipe.
fn classify(bin: &str, path: &PathBuf) -> Probe {
    let Ok(out) = Command::new(path).output() else {
        return Probe::Recipe;
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(stdout.trim())
        && let Some(domain) = v.get("domain").and_then(|d| d.as_str())
    {
        let env: Vec<String> = v
            .get("env_vars")
            .and_then(|e| e.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        return Probe::Domain {
            bin: bin.to_string(),
            domain: domain.to_string(),
            env,
            failed: None,
        };
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let typed = stderr
        .lines()
        .next()
        .map(|l| {
            let mut parts = l.splitn(2, ' ');
            matches!(
                (parts.next(), parts.next()),
                (Some(code), Some(rest))
                    if code.contains('/')
                        && !code.contains(':')
                        && !rest.starts_with("error")
            )
        })
        .unwrap_or(false);
    if typed {
        // A typed stderr error is the probe contract's failure shape:
        // the binary IS a domain probe; the error names what's missing.
        let domain = bin.strip_prefix("tidy-check-").unwrap_or(bin);
        return Probe::Domain {
            bin: bin.to_string(),
            domain: domain.to_string(),
            env: Vec::new(),
            failed: Some(stderr.lines().next().unwrap_or("").to_string()),
        };
    }
    Probe::Recipe
}

fn list() -> ExitCode {
    let all = installed();
    let mut domains = Vec::new();
    for (short, bin, path) in &all {
        let is_probe = if short.starts_with("check-") {
            match classify(bin, path) {
                Probe::Domain {
                    bin,
                    domain,
                    env,
                    failed,
                } => {
                    domains.push((bin, domain, env, failed));
                    true
                }
                Probe::Recipe => false,
            }
        } else {
            false
        };
        if !is_probe {
            println!(
                "{}",
                serde_json::json!({
                    "kind": "recipe",
                    "name": short,
                    "bin": bin,
                    "path": path.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/"),
                })
            );
        }
    }
    for (bin, domain, env, failed) in &domains {
        let missing: Vec<&String> = env.iter().filter(|n| !env_set(n)).collect();
        let mut entry = serde_json::json!({
            "kind": "domain",
            "domain": domain,
            "probe": bin,
            "env_vars": env,
            "missing": missing,
            "ready": failed.is_none() && missing.is_empty(),
        });
        if let Some(err) = failed {
            entry["error"] = serde_json::json!(err);
        }
        println!("{entry}");
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(cmd) = args.next() else {
        return list();
    };
    if cmd == "list" {
        return list();
    }
    let bin = format!("tidy-{cmd}");
    match Command::new(&bin).args(args).status() {
        Ok(status) => ExitCode::from(status.code().unwrap_or(1) as u8),
        Err(_) => {
            eprintln!("tidy/unknown_recipe fix_the_input: no recipe `{bin}` on PATH");
            ExitCode::FAILURE
        }
    }
}
