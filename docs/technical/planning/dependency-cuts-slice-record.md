# Dependency cuts PRD — slice recorded as done

Bookkeeping for the first implementation slice of [`prd-dependency-cuts.md`](../../ai-workflow/prds/prd-dependency-cuts.md). No `Cargo.toml` changes here; code tasks 1–13 already landed.

## What the slice removed or replaced

- **Dropped from default build:** `krilla-svg`, `poll-promise`
- **Comrak:** `default-features = false` (parser + `SyntaxHighlighterAdapter`; Ferrite HTML still uses Ferrite’s syntect/two-face)
- **In-tree replacements:** `palette`, `open`, `dirs`, `sys-locale`, `ctrlc`, `env_logger`, `clap`, `font-kit`

Per-slice technical notes: [`unused-crate-removal.md`](unused-crate-removal.md), [`comrak-default-features.md`](comrak-default-features.md), plus platform/config docs linked from `CHANGELOG.md` tasks 3–13.

## Where completion is recorded

| Artifact | What changed |
|---|---|
| [`ROADMAP.md`](../../../ROADMAP.md) § Fewer third-party crates | Checked boxes for the crates above; section says the slice **ships in v0.3.2**; **`syntect`/`two-face` on fancy-regex** and **`git2` → porcelain** stay open |
| [`CHANGELOG.md`](../../../CHANGELOG.md) § Unreleased | Summary plus a Changed bullet: removed crates, unchanged behavior, ships in v0.3.2 |
| [`README.md`](../../../README.md) | v0.3.2 callout and tech-stack rows (`comrak` default features off, in-tree OKLCH, in-tree platform helpers) |
| [`dependency-replacement-assessment.md`](dependency-replacement-assessment.md) | **Status** line: slice done; remainder of the assessment not implemented |
| [`dependency-cuts-tree-gate.md`](dependency-cuts-tree-gate.md) | Acceptance: ten `cargo tree -i` invocations on the default host + `cargo check` |

## Follow-ups (not in this PRD)

- Point `syntect` and `two-face` at fancy-regex after dropping Oniguruma (highlighting regression pass).
- Optional `git2` → `git` porcelain in `src/vcs/git.rs`.
- Lower-priority owned crates in the assessment table (e.g. `embed-resource`, `chrono`).