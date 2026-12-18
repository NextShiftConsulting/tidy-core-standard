// SPDX-License-Identifier: Apache-2.0
//! `tidy-check-json` — parses a JSON file, prints its top-level type
//! or a typed parse error.

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(about = "Checks that a file is valid JSON.")]
struct Args {
    /// JSON file to check.
    file: PathBuf,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let bytes = match tidy_core::read_bytes(&args.file) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            return ExitCode::FAILURE;
        }
    };
    let text = String::from_utf8_lossy(&bytes);
    match tidy_core::check_json(&text, &args.file) {
        Ok(top) => {
            println!(
                "{}",
                serde_json::json!({
                    "path": args.file.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/"),
                    "valid": true,
                    "top": top,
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
