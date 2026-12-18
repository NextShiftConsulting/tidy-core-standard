// SPDX-License-Identifier: Apache-2.0
//! `tidy-inspect-file` — one file in, one JSON object out: size,
//! sha256, text/binary classification.

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(about = "Inspects one file: size, sha256, text or binary.")]
struct Args {
    /// File to inspect.
    file: PathBuf,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match tidy_core::inspect_file(&args.file) {
        Ok(info) => {
            println!("{}", serde_json::to_string(&info).unwrap());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            ExitCode::FAILURE
        }
    }
}
