// SPDX-License-Identifier: Apache-2.0
//! `tidy-check-core` — the standard probe. Emits the shared probe
//! contract with no credentials and nothing to configure: proof that
//! the install works end to end.

use std::process::ExitCode;

fn main() -> ExitCode {
    println!(
        "{}",
        serde_json::json!({
            "domain": tidy_core::DOMAIN,
            "contract": tidy_core::PROBE_CONTRACT,
            "env_vars": tidy_core::ENV_VARS,
            "status": "ok",
        })
    );
    ExitCode::SUCCESS
}
