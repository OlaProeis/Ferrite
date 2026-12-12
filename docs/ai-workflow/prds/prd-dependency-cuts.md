# Ferrite — Drop unused crates and replace the small platform helpers (PRD)

> **Status:** Implemented 2026-11-28. Ships in v0.3.2.
> **Version target:** v0.3.2 (`0.3.2-experimental`). Separate from LSP, the editor extraction, and the Mermaid extraction.
> **Assessment:** [`dependency-replacement-assessment.md`](../../technical/planning/dependency-replacement-assessment.md).
> **Roadmap:** `ROADMAP.md` § Fewer third-party crates.
> **Consumers:** Human review, then a cyclopsctl task queue. The task split is §8. Do not implement the whole PRD as one unreviewed commit.

## 1. Overview

A Windows build compiles about 541 crates. This PRD removes two dependencies that Ferrite does not call, turns off comrak's unused default features so `clap` can actually leave the tree, and replaces eight direct crates with small code that covers only the calls Ferrite makes:

| Crate | Action |
|---|---|
| `krilla-svg` | Delete from `Cargo.toml` until PDF export Phase 4 |
| `poll-promise` | Delete. Nothing references it |
| `comrak` default features `cli` + `syntect` | Turn off. Keep the parser |
| `palette` | Replace. Oklch → sRGB for CSV column tints |
| `open` | Replace. `open::that` for a path or URL |
| `dirs` | Replace. `config_dir` and `home_dir` |
| `sys-locale` | Replace. `get_locale` |
| `ctrlc` | Replace. Ignore console Ctrl+C |
| `env_logger` | Replace. One stderr logger. The `log` facade stays |
| `clap` | Replace. Three flags in `main.rs` |
| `font-kit` | Replace. List family names and load a family's font bytes |

The replacements live in Ferrite. They take no new crates.io dependency. Lifting them into the FrameWork repo is a later choice, after they have been used here. FrameWork's current crates are Windows tray kits. These helpers are cross-platform, and the font lookup should use the `windows` crate Ferrite already links rather than a second copy of the Win32 bindings.

## 2. Goals

- `Cargo.toml` no longer names `krilla-svg`, `poll-promise`, `palette`, `open`, `dirs`, `sys-locale`, `ctrlc`, `env_logger`, `clap`, or `font-kit`.
- `cargo tree -i <crate>` is empty for each of those names, including `clap` (comrak's CLI feature is what keeps `clap` today).
- `comrak` stays, with `default-features = false`. Preview, GFM tables, tasks, footnotes, HTML export, and PDF export parse as they do now.
- `krilla` stays. PDF export still writes a PDF. `tiny-skia` stays for math preview.
- CSV rainbow columns stay the same colors (within 1/255 per channel of the current `palette` output).
- Opening a path or URL, the config directory, the home directory, the first-run language, US Letter vs A4, console Ctrl+C, `--log-level`, `--new-instance`, positional paths, `--help`, and `--version` behave as they do now.
- The font picker still lists installed families. Loading a named family still returns Regular (or the closest single face) as bytes the existing `fonts.rs` validators accept.
- No new third-party crate is added.

## 3. Non-goals

- **Oniguruma.** Do not switch `syntect` / `two-face` to fancy-regex here. Turning off comrak's `syntect` feature makes that possible later. Highlighting output must not change in this PRD.
- **`git2`, `chrono`, `embed-resource`, `fuzzy-matcher`, `slug`, `walkdir`, `blake3`.** Out of scope. See the assessment for why.
- **egui, eframe, ropey, the comrak parser, hayro, krilla, wry, the terminal, spellcheck, serde.**
- **Vendoring Phosphor or Noto.** `epaint_default_fonts` stays while `eframe` has `default_fonts`.
- **A FrameWork crate, a published crate, or a new Cargo workspace.**
- **PDF Phase 4.** Do not implement Mermaid-as-SVG in PDF. Put `krilla-svg` back when that phase starts.
- **Rewriting DirectWrite, Core Text, or fontconfig.** Family name and file bytes are enough. CSS generics (`sans-serif`) are not a font-kit call site.
- **Reading `RUST_LOG`.** `env_logger::Builder::new()` does not parse it today. The replacement must not start.
- **Changing startup order** past what a replacement requires. The Ctrl+C handler is installed before the logger today. A log line from that handler may still be dropped if it runs before `init`.

## 4. Current state (verified 2026-11-28)

### 4.1 Deletions

- `krilla-svg = "0.7"` is in `Cargo.toml`. No `krilla_svg` reference under `src/`. HTML Mermaid SVG is `src/export/flowchart_svg.rs`. PDF export draws with `krilla` directly (`src/export/pdf/`). The Windows tree still compiles `resvg` and `usvg` because of this line. Phase 4 of [`pdf-export-pipeline.md`](../../technical/planning/pdf-export-pipeline.md) is the reason it was added. [`pdf-export.md`](../../technical/viewers/pdf-export.md) already says Mermaid in PDF is a code block until that phase.
- `poll-promise` is optional, wired only as `async-workers = ["tokio", "poll-promise"]`. No Rust reference. `src/workers/echo_worker.rs` uses `tokio` directly. The feature is off, so neither crate is in the default resolve. `tokio` stays optional.

### 4.2 comrak features

`comrak = "0.22"` uses default features. Those defaults are `cli` and `syntect`. Ferrite never runs the comrak binary. HTML export implements `SyntaxHighlighterAdapter` itself (`src/export/html.rs`) and highlights with Ferrite's own `syntect` and `two-face`. The adapter trait and `Plugins` exist without the `syntect` feature. The feature only adds comrak's `SyntectAdapter`.

`slug` and `regex` are unconditional comrak dependencies. This PRD does not remove them.

### 4.3 Call sites to replace

| Crate | Calls | Files |
|---|---|---|
| `palette` 0.7 | `Oklch::new(lightness, 0.04, hue)` → `Srgb`, 12 hues at 30°. Lightness `0.32` dark, `0.94` light. Clamp each channel to 0..1 | `src/markdown/csv_viewer.rs` `generate_rainbow_colors` |
| `open` 5 | `open::that` on a path or a URL string | `state.rs`, `app/export.rs`, `markdown/widgets.rs`, `markdown/video_render.rs`, `path_utils.rs`, `ui/about.rs`, `ui/settings/about.rs`, `ui/settings/editor.rs` |
| `dirs` 5 | `config_dir()`, `home_dir()` | `config/persistence.rs`, `files/dialogs.rs`, `terminal/pty.rs` |
| `sys-locale` 0.3 | `get_locale()` | `config/settings.rs` `Language::from_system_locale`, `export/pdf/options.rs` `PdfPageSize::locale_default` |
| `ctrlc` 3.5 | `set_handler` once, body is a `log::debug` | `src/main.rs` |
| `env_logger` 0.11 | `Builder::new().filter_level(...).init()` | `src/main.rs` |
| `clap` 4 | `Parser` on `Cli`: positional `paths`, `--log-level`, `--new-instance`, plus generated `--help` and `--version` | `src/main.rs` |
| `font-kit` 0.14 | `SystemSource::select_best_match(FamilyName::Title, Properties::new())` then read `Handle::Path` or `Handle::Memory`. `all_families` for `list_system_fonts` | `src/fonts.rs` only |

`list_system_fonts` drops names that start with `.`, start with `System`, or contain `LastResort`, then sorts case-insensitively. `load_system_font_by_name` asks for the default face (Regular). Emoji loading allows a TTC and uses face index 0. The custom-font path rejects a TTC (`ttcf`) because epaint has no face index there. Those checks stay in `fonts.rs`. The new loader returns bytes.

`Language::from_locale_code` already accepts `en-US`, `en_US`, and a bare language. `PdfPageSize::locale_default` treats a lowercase tag that ends in `-us` as Letter. The locale string we return has to keep that shape.

## 5. Functional requirements

### 5.1 Remove `krilla-svg` and `poll-promise`

- Delete the `krilla-svg` dependency.
- Delete `poll-promise`. Change `async-workers` to `["tokio"]` only. Leave the feature off by default. Do not call `tokio` from the default build.
- `cargo tree -i krilla-svg` and `cargo tree -i poll-promise` print nothing.
- `krilla`, `tiny-skia`, and math preview stay.
- In [`pdf-export.md`](../../technical/viewers/pdf-export.md), state that `krilla-svg` is not in the tree until Phase 4 adds it back. Do not delete the Phase 4 description from [`pdf-export-pipeline.md`](../../technical/planning/pdf-export-pipeline.md).

### 5.2 Turn off comrak's default features

```toml
comrak = { version = "0.22", default-features = false }
```

- Do not enable `cli`, `syntect`, or `shortcodes`.
- Preview and both exporters still call `parse_document`, `Arena`, `Options`, `Plugins`, `markdown_to_html_with_plugins`, and `SyntaxHighlighterAdapter`.
- This lands before the `clap` replacement. It is not the comrak 1.0 bump. Do not combine them.

### 5.3 `palette` → Oklch in-tree

- New module `src/util/oklch.rs`. Public function takes lightness, chroma, and hue in degrees, and returns linear-light clamped sRGB as three `f32` in 0.0..=1.0. Use Björn Ottosson's Oklch (OKLab → LMS → linear sRGB). Hue 0 is the +a axis, same convention as `palette` 0.7.
- `generate_rainbow_colors` keeps the constants it has now (`12`, chroma `0.04`, lightness `0.32` / `0.94`, 30° steps) and converts through this function into `Color32`.
- Before deleting `palette`, record the 24 current `Color32` values (12 dark, 12 light) as a test fixture. The new function must match each channel within 1.

### 5.4 `open`

- `src/platform/open_target.rs`: `open_that(target: impl AsRef<OsStr>) -> std::io::Result<()>`.
- Spawn and return. Do not wait for the child. A hung handler must not freeze the UI.
- Windows: `ShellExecuteW` with verb `open` via the `windows` crate (`Win32_UI_Shell` is already enabled). A return value `<= 32` is an error.
- Linux: `xdg-open`. macOS: `/usr/bin/open`. Missing helper is an error.
- Empty target is an error.
- Call sites that pass a path or a URL keep passing that same string. Do not fetch the URL. Do not shell out through `cmd /c start`.

### 5.5 `dirs`

- `src/platform/known_paths.rs`: `config_dir() -> Option<PathBuf>`, `home_dir() -> Option<PathBuf>`.
- Home is `HOME`, then `USERPROFILE`. Absent or empty means `None`.
- Config dir:
  - Windows: `APPDATA` (this is `FOLDERID_RoamingAppData`, which is what `dirs` 5 returns).
  - macOS: `home_dir().join("Library/Application Support")`.
  - Other Unix: `XDG_CONFIG_HOME` if it is absolute, otherwise `home_dir().join(".config")`.
- `None` when the base env var is missing. Do not invent `C:\` or `/`.
- `persistence.rs`, the file dialog's starting folder, and the terminal's home fallback call these. Config files stay under the same directory they use today.

### 5.6 `sys-locale`

- `src/platform/system_locale.rs`: `get_locale() -> Option<String>`.
- Windows: `GetUserDefaultLocaleName`. A short `extern "system"` is enough. Do not add a `windows` feature only for this.
- Unix: first non-empty of `LC_ALL`, `LC_MESSAGES`, `LANG`. Strip a `.` codeset and a `@` modifier (`en_US.UTF-8` → `en_US`). `C` and `POSIX` mean `None` so the existing English fallback applies.
- Normalize nothing else. `from_locale_code` already accepts `_` and `-`. `locale_default` needs a hyphenated `-us` suffix, so replace `_` with `-` in the string this function returns.
- Failure is `None`. Do not guess from the Ferrite language setting (that setting is what first-run is trying to choose).

### 5.7 `ctrlc`

- `src/platform/console_interrupt.rs`: `ignore_ctrl_c()`.
- Windows: `SetConsoleCtrlHandler` that returns `TRUE` for `CTRL_C_EVENT` and `FALSE` otherwise. No console (GUI subsystem) is success, not a startup failure.
- Unix: ignore `SIGINT` with `sigaction` (or the libc `signal` wrapper already in the standard library's process side). Do not ignore `SIGTERM`.
- The closure's only job today is to stop the process from dying. Keep a `log::debug` if the logger exists. Do not take down the integrated terminal's own Ctrl+C.

### 5.8 `env_logger`

- `src/logging.rs` implements `log::Log`. `init(level: log::LevelFilter)` sets the max level and the logger.
- Write one line per record to stderr: level, target, message. No timestamps required.
- Honor the filter. A record above the max level is not written. Ferrite's `LogLevel::to_level_filter()` stays the source of the level (CLI, else config, else Warn).
- Do not read `RUST_LOG`.
- `log` stays a direct dependency. About 62 files use the macros. Do not replace those macros.

### 5.9 `clap`

- `src/cli.rs` parses `std::env::args_os()`.
- `paths: Vec<PathBuf>` positionals, in order.
- `--log-level <LEVEL>` / `--log-level=<LEVEL>`. Same `parse_log_level` words as today (`debug`, `info`, `warn`/`warning`, `error`, `off`/`none`).
- `--new-instance` sets the flag.
- `--help` and `-h` print the command name, version, the three arguments, and return a result that `main` exits 0 on. `--version` and `-V` print the package version and exit 0.
- An unknown flag or a missing `--log-level` value exits non-zero with one line on stderr.
- `--` ends flags. Anything after it is a path, including a path that starts with `-`.
- No other flags. Do not pull `clap` back in through a dev-dependency.

This task starts only after §5.2. Otherwise `cargo tree -i clap` still finds comrak's CLI.

### 5.10 `font-kit`

- New module `src/platform/system_fonts.rs`. `fonts.rs` is the only caller.
- **List.** Walk font files and read the OpenType `name` table. Prefer typographic family (name id 16) over font family (name id 1). Return the same filtered, sorted, deduplicated list `list_system_fonts` returns now. Cache it. `is_font_available` stays a lookup in that list.
- **Load.** Case-insensitive family match. Prefer subfamily Regular / weight 400 (name id 17, then 2). If none, the first face of that family. Return owned bytes.
- **Directories,** non-recursive symlink loops, files ending in `.ttf`, `.otf`, `.ttc`, `.otc` only:
  - Windows: `%WINDIR%\Fonts` and `%LOCALAPPDATA%\Microsoft\Windows\Fonts`.
  - macOS: `/System/Library/Fonts`, `/Library/Fonts`, `~/Library/Fonts`.
  - Linux: `$XDG_DATA_HOME/fonts` or `~/.local/share/fonts`, `/usr/local/share/fonts`, `/usr/share/fonts`, and each `$XDG_DATA_DIRS` entry's `fonts` directory.
- **Collections.** A TTC/OTC is several faces. The emoji path may still take the collection bytes and index 0. The custom-font path keeps rejecting `ttcf`. Do not change that policy in `fonts.rs`.
- A missing family is `Err`, the same way `load_system_font_by_name` fails today. A font file that fails to parse is skipped during listing, not a panic.
- Do not add `fontconfig`, `dwrote`, `core-text`, `freetype`, or `yeslogic-fontconfig-sys`.
- Ship a unit test that reads the `name` table of a font already in the repo (a bundled face under `assets/`) and asserts the family string.

Variable fonts and optical sizes: `Properties::new()` is the default instance. Returning the default instance of the file is enough. Do not implement the full font-kit matcher.

## 6. Acceptance

- The ten crate names in §2 are gone from `[dependencies]` and from `cargo tree -i`.
- `comrak` is still `0.22` with default features off. A markdown fixture with a table, a task list, a footnote, and a fenced code block still previews and still exports HTML.
- PDF export of a short note still produces a PDF. Math preview of `$E = mc^2$` still rasterizes.
- Rainbow fixture test passes.
- `ferrite --help`, `ferrite --version`, `ferrite --new-instance`, `ferrite --log-level info`, and `ferrite file.md` do what they do today. `ferrite --nope` exits non-zero.
- First launch with no config still picks a language from the OS locale, and a US locale still defaults the PDF page size to Letter.
- Config still loads from the same directory (`%APPDATA%\Ferrite` on Windows, `~/Library/Application Support` on macOS, `$XDG_CONFIG_HOME` or `~/.config` on Linux).
- Ctrl+C in a console that launched Ferrite does not exit the process.
- The settings font list is non-empty on a normal desktop, and choosing a known family (Segoe UI, or DejaVu Sans, or Helvetica) still loads bytes that pass the existing magic-byte check.
- `cargo check` and the targeted tests in §7 pass. No new crate in `Cargo.toml`.

## 7. Tests

Targeted tests only. Do not require a full `cargo test` from the implementer of a single task. The queue's usual full run still happens once at the end.

| Area | Test |
|---|---|
| Oklch | Fixture of the 24 current rainbow colors, ±1 per channel. One out-of-gamut hue clamps instead of panicking |
| Locale string | `en_US.UTF-8@euro` → `en-US`. `C` and empty → `None` |
| Paths | With `HOME` / `XDG_CONFIG_HOME` / `APPDATA` set in the test process, the joined path is what §5.5 says. Missing var → `None` |
| Open | Empty target errors. Command choice is covered by a pure function (windows / linux / macos) that the platform call uses. Do not launch a real app in CI |
| CLI | Args table: paths, `--log-level=debug`, `--new-instance`, `--`, unknown flag, missing value. Help/version return a value. They do not call `process::exit` inside the parser |
| Log | A `Log` impl records only records at or below the filter. No global `set_logger` in the unit test |
| Fonts | Name-table test on a bundled font file. A temp dir with one `.ttf` and one `.txt` lists only the font |
| comrak | Existing markdown parse / HTML export test, or one new test if none covers a table plus a fence |
| Tree | `cargo tree -i` for each removed crate, run once after the last task |

Ctrl+C and ShellExecute are manual: from a terminal, Ctrl+C leaves the window up; a `https://` link and a local folder still open.

## 8. Suggested task split

Each task is one branch off this PRD. Later tasks assume the earlier deletions have landed.

1. **Delete `krilla-svg` and `poll-promise`.** Lockfile update. PDF and math smoke. Doc line in `pdf-export.md`.
2. **`comrak` default-features off.** Confirm preview and HTML export compile and a fixture still highlights (our syntect, not comrak's).
3. **Oklch.** Fixture recorded while `palette` is still available, then the dependency goes.
4. **`open`, `dirs`, `sys-locale`, `ctrlc`.** Independent modules. One task is fine. They do not share types.
5. **Logger and CLI.** After task 2. Remove `env_logger` and `clap` together so `main.rs` changes once.
6. **System fonts.** Last. Remove `font-kit` only when `list_system_fonts` and `load_system_font_by_name` read the new module.

## 9. Docs

When the code lands (update phase, not during implementation):

- Check the matching boxes in `ROADMAP.md` § Fewer third-party crates. Leave the syntect/fancy-regex and `git2` boxes open.
- One line in `CHANGELOG.md` under Unreleased: the crates that left, and the link back to this PRD.
- The assessment stays the decision record. Add a status line that this slice is implemented and the rest is not.

## 10. Risks

| Risk | What we do |
|---|---|
| Rainbow colors shift by more than a rounding error | The fixture is the gate. If Ottosson and `palette` disagree by more than 1, adjust the conversion until the fixture passes. Do not retune lightness or chroma |
| comrak without default features fails to compile an API we use | Stop. The adapter and `Plugins` were verified present without `syntect` on 0.22.0. If a patch release moves them, pin `=0.22.0` or keep the feature that exports them. Do not turn `cli` back on to fix a parser problem |
| Font list misses fonts installed only through fontconfig aliases | Accepted. Ferrite asks for real family titles (`Segoe UI Emoji`, a name from the picker). Aliases like `sans-serif` are not call sites |
| Regular face picked wrong inside a family with many files | Prefer name id 17/2 equal to `Regular`, then weight 400. Document the choice in the module. A follow-up can add weight if a picker needs Bold |
| `ShellExecuteW` needs COM already initialized | The GUI is up before link opens. Startup "open with" paths happen after the window exists today. If a call site runs before that, `CoInitializeEx` once is acceptable. Do not add a crate for it |
| Ctrl+C handler also swallows Ctrl+Break | Handle only `CTRL_C_EVENT`. Return false for break and close |
| `xdg-open` absent on a minimal Linux | Return the spawn error. The existing callers already toast or log `open::that` failures |
