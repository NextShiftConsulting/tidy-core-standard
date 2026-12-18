// SPDX-License-Identifier: Apache-2.0
//! `tidy-measure-text` — counts bytes, chars, words and lines in a
//! file and prints the counts plus the file's sha256.

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(about = "Measures a text file: bytes, chars, words, lines, sha256.")]
struct Args {
    /// File to measure.
    file: PathBuf,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match tidy_core::read_bytes(&args.file) {
        Ok(bytes) => {
            let m = tidy_core::measure_text(&bytes);
            println!(
                "{}",
                serde_json::json!({
                    "path": args.file.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/"),
                    "bytes": m.bytes,
                    "chars": m.chars,
                    "words": m.words,
                    "lines": m.lines,
                    "sha256": m.sha256,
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
