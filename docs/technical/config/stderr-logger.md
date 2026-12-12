# In-tree stderr logger

In-tree process logger (no `env_logger` in `Cargo.toml`). The `log` facade and existing `log::` macros are unchanged.

## Key files

| File | Purpose |
|------|---------|
| `src/logging.rs` | `log::Log` impl, `init`, test helpers |
| `src/config/settings.rs` | `LogLevel::to_level_filter()` — level source (config / CLI, not `RUST_LOG`) |
| `src/main.rs` | `logging::init` after `platform::ignore_ctrl_c()`; level CLI → config → Warn |

## Behaviour

- **`logging::init(LevelFilter)`** — `log::set_max_level` + `log::set_logger` (single static `FerriteLogger`).
- **No `RUST_LOG`** — only the passed filter matters (same as today’s `env_logger::Builder::filter_level` setup).
- **Format** — one line to stderr per record: `{LEVEL} {target}: {message}` (no timestamp). Example: `WARN ferrite::app: disk full`.
- **Filter** — `record_enabled` treats `LevelFilter::Off` as silent; otherwise `metadata.level() <= filter`. The `Log` impl uses `log::max_level()` after `init`.

## Test helpers

Unit tests must not call `set_logger`. They use:

- `record_enabled(metadata, filter)` for filter behaviour.
- `write_record(record, &mut Vec<u8>)` for the line format.

Run: `cargo test logging`.

Ctrl+C is ignored via `platform::ignore_ctrl_c()` before `logging::init` so console launches do not exit before the logger is installed; debug lines from that handler appear once logging is up.