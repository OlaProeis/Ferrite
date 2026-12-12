# Dependency cuts — resolved-tree acceptance gate

Post-slice verification from [`prd-dependency-cuts.md`](../../ai-workflow/prds/prd-dependency-cuts.md) §2. Run after tasks 1–13 land so no direct or default-host edge for the removed set is missed.

## Commands

From the repo root (default host target — no `--target all`):

```text
cargo tree -i krilla-svg
cargo tree -i poll-promise
cargo tree -i palette
cargo tree -i open
cargo tree -i dirs
cargo tree -i sys-locale
cargo tree -i ctrlc
cargo tree -i env_logger
cargo tree -i clap
cargo tree -i font-kit
```

Pass when each invocation prints **no** dependency tree. Cargo typically reports `error: package ID specification … did not match any packages`, or for `dirs` on Windows, `warning: nothing to print.` with exit code 0.

Also confirm `cargo check` succeeds and `[dependencies]` in `Cargo.toml` does not name any of the ten crates. **comrak** must stay at **0.22** with `default-features = false`.

## Outcome (2026-11-28)

All ten inverse trees are empty on the default Windows host graph. `Cargo.lock` has no package entries for krilla-svg, poll-promise, palette, open, sys-locale, ctrlc, env_logger, clap, or font-kit.

### `dirs` and other targets

Ferrite no longer depends on `dirs` directly ([`known-paths.md`](../platform/known-paths.md)). `cargo tree -i dirs` on the default host is empty. With `cargo tree -i dirs --target all`, **wry** may still pull **`dirs`** for some platform backends; that edge is outside the PRD’s direct-replacement set and does not fail this gate.

## Related docs

- [`dependency-cuts-slice-record.md`](dependency-cuts-slice-record.md) — ROADMAP/CHANGELOG bookkeeping for the slice.
- [`comrak-default-features.md`](comrak-default-features.md) — why comrak must not re-enable CLI/`clap`.