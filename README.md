# tidy-core-standard

The digest cookbook for TidyAgent — small programs that work with
**nothing configured**: no API keys, no services, no network.

Each program (a **recipe**) reads arguments, prints one JSON object
per line on success, and prints a typed error code on failure.

## Recipes

| Recipe | What it does |
|---|---|
| `tidy-check-core` | Probe — proves the install works, emits the shared probe contract |
| `tidy-list-files` | Walk a directory → path, size, sha256 per file |
| `tidy-inspect-file` | One file → size, sha256, text/binary |
| `tidy-check-json` | File is valid JSON? Prints the top-level type |
| `tidy-check-toml` | File is valid TOML? Prints the top-level type |
| `tidy-measure-text` | Bytes, chars, words, lines, sha256 |
| `tidy-list-outcomes` | Dump an `outcomes.toml` as JSON lines |
| `tidy-inspect-distro` | Show a distribution manifest's cookbooks + recipes |
| `tidy-seal-corpus` | One digest over a whole directory — changes if any file does |

## The safety bar

This cookbook reads **no environment variables** (`ENV_VARS` is empty),
opens **no sockets**, spawns **no subprocesses**, and writes only to
stdout. That makes it the recipe set that proves a TidyAgent install
works before any credentials exist — and the reference cookbook for
the recipe grammar.

## Use

```bash
cargo install --path crates/tidy-seal-corpus   # or `tidy-get standard`
tidy-check-core
tidy-seal-corpus ./src
```

Errors are typed: `tidy-core/not_found fix_the_input: no such path: …`
— the group word says what to do next.

## The `tidy` umbrella

`tidy` is the front door — one binary that finds every `tidy-*` recipe
on PATH and runs it:

```bash
tidy                    # list installed recipes + domain readiness
tidy seal-corpus ./src  # same as running tidy-seal-corpus
```

The readiness report runs each `tidy-check-<domain>` probe and shows
which environment variables a cookbook still needs — the answer to
"what do I have" and "why doesn't it work" in one list.
