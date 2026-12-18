// SPDX-License-Identifier: Apache-2.0
//! `tidy-seal-corpus` — digest-of-digests over a directory: one
//! manifest digest that changes if any file under it changes.

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(about = "Seals a directory: prints file count and a digest over every file's sha256.")]
struct Args {
    /// Directory to seal.
    dir: PathBuf,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match tidy_core::seal_corpus(&args.dir) {
        Ok(seal) => {
            println!(
                "{}",
                serde_json::json!({
                    "dir": args.dir.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/"),
                    "files": seal.files,
                    "digest": seal.digest,
                })
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            ExitCode::FAILURE
        }
    }
}
