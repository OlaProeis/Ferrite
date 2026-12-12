# Open a path or URL without the `open` crate

`platform::open_that` launches the OS handler for a path or URL and returns as soon as the launch is issued. The UI thread does not wait on the handler.

## API

`src/platform/open_target.rs`:

| Item | Role |
|------|------|
| `open_that(target)` | `std::io::Result<()>`. An empty target is `InvalidInput`. |
| `select_open_command(target_os)` | Pure launcher choice. Tests use this so they never start a process. |

`target_os` is a `std::env::consts::OS` string.

| OS | Launcher |
|----|----------|
| `windows` | `ShellExecuteW` via the `windows` crate (`Win32_UI_Shell`), verb `open`. A return `<= 32` is an error. |
| `linux` (and other non-macOS) | Spawn `xdg-open` with the target as the only argument. A missing binary is the spawn error. |
| `macos` | Spawn `/usr/bin/open`. |

Stdin, stdout, and stderr of the spawned helper are null. There is no `cmd /c start` and no HTTP fetch.

## Call sites

Same path or URL strings as the old `open::that` calls:

- `state::complete_external_file_open`
- `path_utils::open_in_file_manager`
- Formatted link open (`markdown/widgets.rs`)
- Video embed browser open (`markdown/video_render.rs`)
- HTML/PDF export “open after export” (`app/export.rs`)
- About and settings links (`ui/about.rs`, `ui/settings/about.rs`)
- Spellcheck personal-dictionary file (`ui/settings/editor.rs`)

## Tests

`cargo test --bin ferrite open_target` checks the empty-target error and the three launcher names. It does not launch a handler.
