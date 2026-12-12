# Hand-rolled CLI parser (clap replacement)

Hand-rolled argv parsing for Ferrite startup (no `clap` in `Cargo.toml`). User-visible flags and messages match former clap 4 behaviour.

## Key files

| File | Purpose |
|------|---------|
| `src/cli.rs` | `parse_args`, `parse_log_level`, `CliRequest`, help formatting |
| `src/main.rs` | `resolve_cli_from_args` → help/version exit 0, parse error stderr + exit 2, then `ParsedCli` for startup |

## API

- **`parse_args(args)`** — Full argv (`args[0]` = program name, from `std::env::args_os()`).
- **`CliRequest::Run(ParsedCli)`** — `paths: Vec<PathBuf>` in order, optional `log_level`, `new_instance`.
- **`CliRequest::Help(CliHelp)`** — `-h` vs `--help` via `short`; print with `CliHelp::format()` (matches clap short/long layout).
- **`CliRequest::Version(String)`** — `{CARGO_PKG_NAME} {CARGO_PKG_VERSION}` (e.g. `ferrite 0.3.1`).
- **`CliError`** — Single-line `Display` for stderr; caller maps to exit code. No `process::exit` inside the parser.

## Supported flags

| Flag | Behaviour |
|------|-----------|
| `--log-level <LEVEL>` / `--log-level=<LEVEL>` | `parse_log_level`: `debug`, `info`, `warn`/`warning`, `error`, `off`/`none` |
| `--new-instance` | Sets `ParsedCli::new_instance` |
| `-h`, `--help` | Help result (not an error) |
| `-V`, `--version` | Version result (not an error) |
| `--` | Remaining tokens are paths, including names starting with `-` |

Flags may appear between positional paths (order of paths is preserved).

Unknown flags and a missing `--log-level` value use the same one-line error strings as clap (`error: unexpected argument …`, `error: a value is required for '--log-level <LEVEL>' …`).

## Tests

Table-driven cases in `src/cli.rs` (`#[cfg(test)]`). Run: `cargo test cli`.

`main` also has `cli_startup_tests` (`resolve_cli_from_args`) for help/version/error/run mapping without spawning the GUI.

## Startup mapping

| Outcome | stdout/stderr | Exit |
|---------|----------------|------|
| `--help` / `-h` | help text on stdout | 0 |
| `--version` / `-V` | one line on stdout | 0 |
| Parse error | one line on stderr | 2 |
| Run | continues (paths, `--log-level`, `--new-instance`) | — |

Pair with `logging::init` in `stderr-logger.md` for effective log level **CLI → config → Warn**.