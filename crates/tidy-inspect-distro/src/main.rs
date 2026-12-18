// SPDX-License-Identifier: Apache-2.0
//! `tidy-inspect-distro` — reads a distribution manifest and prints
//! its name, description and cookbook list as one JSON object.

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(about = "Inspects a tidyagent distribution manifest.")]
struct Args {
    /// Path to a distro .toml manifest.
    file: PathBuf,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match tidy_core::inspect_distro(&args.file) {
        Ok(d) => {
            println!("{}", serde_json::to_string(&d).unwrap());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            ExitCode::FAILURE
        }
    }
}
