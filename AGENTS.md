# AGENTS.md — instructions for agents working in this repo

## What this is

The digest cookbook for TidyAgent — `tidy-*` recipe binaries over
pure local utilities, sharing the `tidy-core` engine crate. It is a
**contributor module**: self-contained, user-installable, and the
reference cookbook for the recipe contract. The dev module (authoring
rules, ports, acceptance) is the private `tidyagent` repo.

## Git commits

**Never add AI attribution of any kind** to commit messages, code
comments, docs or PR bodies. Author:
`RudyMartin <RudyMartin@users.noreply.github.com>`. Conventional
Commits with scopes.

Changes reach `main` through a pull request, never a direct push.

## Rules for this repo

- **Rust only.** No Python files, including tooling.
- **No credentials** — ever. `ENV_VARS` stays empty; no `env::var`
  outside the engine, no network, no subprocess. That is the
  cookbook's contract, not a preference.
- **Names.** Every new public name passes the naming review in
  `docs/NAMING-REVIEW.md`.

## Layout

- `crates/tidy-core`: the engine — file walks, digests, parsers,
  typed errors.
- `crates/tidy-<verb>-<object>`: the recipes — thin, one call each.
- `tools/`: vendored gate tooling (`repo-guard`, `secret-scan`) — same
  binaries CI runs.

## Before you send work

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```
