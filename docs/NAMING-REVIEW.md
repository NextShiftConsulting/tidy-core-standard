# NAMING-REVIEW — tidy-core-standard

Every public name this repo introduces, with the collision search and
the ruling. A cookbook is not accepted while a word is open or a
collision unfixed.

| Kind | Name | Source of word | Ruling |
|---|---|---|---|
| Repo | `tidy-core-standard` | `tidy` + `core` + `standard` | Pass. "standard" matches the distro name it ships in (`distros/standard.toml`). Engine crate `tidy-core`, domain `core`. |
| Engine | `tidy-core` | `tidy` + `core` | Pass. Follows the `tidy-<domain>` engine pattern (`tidy-linear`, `tidy-prose`). |
| Recipe | `tidy-check-core` | verbs `check`; object `core` | Pass. The shared probe shape `tidy-check-<domain>`. Reads no credentials — emits `DOMAIN`, `ENV_VARS` (empty), `PROBE_CONTRACT` to prove install identity. |
| Recipe | `tidy-list-files` | `list` + `files` | Pass. Same `list <noun>` shape as `tidy-list-issues`/`tidy-list-labels`. |
| Recipe | `tidy-inspect-file` | `inspect` + `file` | Pass. `inspect` is the evidence-reading verb. |
| Recipe | `tidy-check-json` | `check` + `json` | Pass. `check` = "will it clear" — parses and reports validity. |
| Recipe | `tidy-check-toml` | `check` + `toml` | Pass. Same ruling as `tidy-check-json`. |
| Recipe | `tidy-measure-text` | `measure` + `text` | Pass. `measure` produces readings, never verdicts — this recipe emits counts only. |
| Recipe | `tidy-list-outcomes` | `list` + `outcomes` | Pass. Reads an `outcomes.toml`; object is the estate's own word. |
| Recipe | `tidy-inspect-distro` | `inspect` + `distro` | Pass. Reads a distribution manifest. |
| Recipe | `tidy-seal-corpus` | `seal` + `corpus` | **Open — sent to maintainer.** `seal` is estate vocabulary (the corpus-seal digest pattern) but is not a glossary verb yet. Fallback if rejected: `tidy-inspect-corpus`. |

## Collision search

crates.io: `tidy-core`, `tidy-check-core`, `tidy-list-files`,
`tidy-inspect-file`, `tidy-check-json`, `tidy-check-toml`,
`tidy-measure-text`, `tidy-list-outcomes`, `tidy-inspect-distro`,
`tidy-seal-corpus` — searched 2025-12, no collisions.

## Error namespace

`tidy-core/{not_found, not_a_file, io, parse}` — program namespace
matches the engine crate; groups are glossary §6 words
(`fix_the_input`, `try_again_later`).
