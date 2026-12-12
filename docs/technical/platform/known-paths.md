# Config and home directories without the `dirs` crate

`platform::config_dir` and `platform::home_dir` resolve the same base folders `dirs` 5 used, via environment variables only. Ferrite does not invent `C:\` or `/` when a required variable is missing or empty.

## API

`src/platform/known_paths.rs`:

| Item | Role |
|------|------|
| `home_dir()` | `HOME`, then `USERPROFILE`. Empty or unset → `None`. |
| `config_dir()` | Platform base config folder (no app name). |
| `home_dir_from(get_var)` | Pure home resolver for tests. |
| `config_dir_for_os(target_os, home, get_var)` | Pure config resolver for tests and cross-platform assertions. |

`target_os` is a `std::env::consts::OS` string.

| OS | Config base |
|----|-------------|
| `windows` | `%APPDATA%` only (Roaming AppData, same as `dirs` 5 `config_dir`). |
| `macos` | `home_dir()` + `Library/Application Support`. |
| Other Unix | Absolute `XDG_CONFIG_HOME` if set (leading `/` per XDG); otherwise `home_dir()` + `.config`. |

`get_config_dir()` in `config/persistence.rs` still joins `ferrite` after `config_dir()` (plus portable / `FERRITE_DATA_DIR` overrides).

## Call sites

- `config/persistence.rs` — `get_config_dir()` fallback after portable mode
- `files/dialogs.rs` — folder picker initial directory fallback to home
- `terminal/pty.rs` — PTY working directory fallback when `current_dir` fails

## Tests

`cargo test --bin ferrite known_paths` exercises env rules through the pure helpers (including Windows, macOS, and Linux join paths on any host). `cargo tree -i dirs` shows no direct ferrite dependency; transitive `dirs` may remain in the lockfile from other crates until those are replaced.