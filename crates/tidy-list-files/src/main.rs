// SPDX-License-Identifier: Apache-2.0
//! `tidy-list-files` — walks a directory, prints one JSON object per
//! file: path, size, sha256.

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(about = "Lists every file under a directory with its sha256.")]
struct Args {
    /// Directory to walk.
    dir: PathBuf,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match tidy_core::list_files(&args.dir) {
        Ok(files) => {
            for f in &files {
                println!("{}", serde_json::to_string(f).unwrap());
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            ExitCode::FAILURE
        }
    }
}
