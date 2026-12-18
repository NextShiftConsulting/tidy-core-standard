// SPDX-License-Identifier: Apache-2.0
//! `tidy-list-outcomes` — reads an `outcomes.toml` manifest and prints
//! one JSON object per declared outcome code.

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(about = "Lists the outcome codes declared in an outcomes.toml.")]
struct Args {
    /// Path to an outcomes.toml file.
    file: PathBuf,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match tidy_core::list_outcomes(&args.file) {
        Ok(entries) => {
            for e in &entries {
                println!("{}", serde_json::to_string(e).unwrap());
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            ExitCode::FAILURE
        }
    }
}
