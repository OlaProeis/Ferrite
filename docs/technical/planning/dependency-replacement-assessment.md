# Dependency replacement assessment

**Status (2026-11-28):** The first implementation slice in [`prd-dependency-cuts.md`](../ai-workflow/prds/prd-dependency-cuts.md) is done (`krilla-svg`, `poll-promise`, comrak default-features off, `palette`, `open`, `dirs`, `sys-locale`, `ctrlc`, `env_logger`, `clap`, `font-kit`). The rest of this assessment — syntect/two-face on fancy-regex, `git2` porcelain, and the lower-priority owned crates below — is not implemented.

Measured 2026-11-28 against Ferrite 0.3.1 (`Cargo.toml`, `Cargo.lock`, `src/`, `build.rs`). There was no earlier crate-by-crate audit in `docs/`. Related notes that already exist: `G:\DEV\FrameWork\docs\ferro-packs.md` (editor and Mermaid are planned extractions of our code; egui stays until `ferrowinui` is mature), `docs/ai-workflow/prompts/serde-yaml-replacement.md` (done: `serde_norway`), `docs/ai-workflow/prompts/notify-8-upgrade.md`, and `docs/technical/planning/pdf-export-pipeline.md` (why `hayro` / `krilla`).

This is a decision record. It does not change `Cargo.toml`. The first implementation slice is [`prd-dependency-cuts.md`](../ai-workflow/prds/prd-dependency-cuts.md): delete `krilla-svg` and `poll-promise`, turn off comrak's default features, and replace `palette`, `open`, `dirs`, `sys-locale`, `ctrlc`, `env_logger`, `clap`, and `font-kit`.

## What was counted

- **Windows default build:** 541 distinct crates in `cargo tree` (normal + build edges). That is the tree a normal Windows `cargo build` compiles.
- **All-target resolve:** 668 crate names, 781 versions. Cargo locks Linux, macOS, and Windows together, so this number is larger than any one build. 83 names appear more than once. `windows-sys` is the worst, at 6 versions. Rewriting a leaf crate does not merge those copies.
- **Direct dependencies:** 60 edges from `ferrite`. About 55 are in the Windows default build. Linux adds `gtk`, `gdkx11`, and `tikv-jemallocator` and drops `windows` and `mimalloc`. `embed-resource` is build-only. `tempfile` is dev-only. `tokio` and `poll-promise` are behind `async-workers`, which is off, so they are not in the current resolve.
- **Source:** 216 Rust files. Usage below is from imports and call sites in `src/` and `build.rs`.

**Slice** is how much of that crate's job Ferrite actually calls.

**Exclusive** is how many crate names in the all-target resolve are reachable only through that one direct dependency. Shared crates ( `regex`, `image`, `windows-sys`, `syntect`) stay if anything else still needs them, so exclusive is the honest "what leaves if we delete this line". Closure sizes are much larger and overlap. `eframe`'s closure is 367 because it contains the whole GUI stack. Its exclusive count is 103.

**Difficulty** is the cost of an owned crate that covers only Ferrite's slice, scored 1–10:

| Score | Meaning |
|---|---|
| 1–2 | An afternoon. Pure Rust. Easy to test. |
| 3–4 | A small cross-platform helper. |
| 5–6 | A real library with a bounded spec. |
| 7–8 | An OS subsystem or a large spec, plus FFI. |
| 9–10 | A product. Replacing it means rewriting Ferrite. |

## Where the crate count actually comes from

Most of the 541 are four stacks, plus one dependency nothing calls:

| Stack | What it costs on a Windows build | Direct crates |
|---|---|---|
| GUI | `eframe` exclusive 103 (winit, glow, glutin, accesskit, wgpu types even with the glow backend) | `eframe`, `egui`, patched `epaint` |
| WebView video embeds | `wry` closure 231, exclusive 36 (`webview2-com`, and on Linux `webkit2gtk`) | `wry`, `gtk`, `gdkx11` |
| File dialogs | `rfd` closure 164, exclusive 20 (GTK portal, Cocoa) | `rfd` |
| PDF + math + SVG | `hayro` closure 85, `krilla` closure 74, `krilla-svg` closure 95 | `hayro`, `krilla`, `krilla-svg`, `pulldown-latex`, `formulary`, `skrifa`, `tiny-skia` |
| Native code we compile | Oniguruma (`onig`), libgit2 (`libgit2-sys`), resvg/usvg | via `syntect` / `two-face` / `comrak` defaults, `git2`, `krilla-svg` |

`comrak` 0.22's **default features are `cli` and `syntect`**. Ferrite never runs the comrak binary. HTML export implements `SyntaxHighlighterAdapter` itself (`src/export/html.rs`) and highlights with our own `syntect` + `two-face`. The adapter trait is in comrak unconditionally. The `syntect` feature only adds comrak's own `SyntectAdapter`. Turning default features off is safe for the API we call (`parse_document`, `Arena`, `Options`, `Plugins`, `markdown_to_html_with_plugins`).

That feature switch does **not** remove `syntect`, Oniguruma, `clap`, `slug`, or `regex` from Ferrite's tree. Those stay because Ferrite depends on them itself, or because comrak depends on `slug` and `regex` with no feature flag. It does drop comrak's CLI-only crates (`shell-words`, `xdg`) and it stops comrak from forcing `syntect/regex-onig`, which is the gate for dropping Oniguruma later.

## Do these first

These cut crates without writing a replacement.

1. **Take `krilla-svg` off the default build.** Nothing under `src/` calls it. HTML Mermaid export builds SVG with `src/export/flowchart_svg.rs`. The crate still compiles `resvg` and `usvg` into the Windows tree, and it is the only reason about 18 names are in the resolve. PDF export's own roadmap keeps it for later: Phase 4 embeds Mermaid as vectors through `krilla-svg` (`docs/technical/viewers/pdf-export.md`, `docs/technical/planning/pdf-export-pipeline.md`). Remove it from the default dependencies now, and add it back when that phase starts. `krilla` itself stays; the PDF writer already uses it.
2. **Set `comrak` to `default-features = false`.** Keeps the parser and the highlighter adapter. Drops the CLI feature and comrak's private syntect edge.
3. **Delete `poll-promise`.** Optional, and nothing references it. `async-workers` uses `tokio` directly in `src/workers/echo_worker.rs`, and that feature is off, so neither crate is in the default tree. Leave the feature flag until a real worker exists. Do not add a runtime to the default build.
4. **Point `syntect` and `two-face` at the fancy-regex builds** (`default-fancy` / `syntect-fancy`) after comrak stops forcing `regex-onig`. That removes Oniguruma, which is a C library (`onig` 6.5.1 is in the Windows tree today). Highlighting can differ from the onig engine. Treat it as a behavior change and compare a handful of languages, including PowerShell and TypeScript from two-face.

`egui-phosphor` is a font payload plus `add_to_fonts`. Vendoring the Phosphor TTF drops that crate (exclusive 1). `epaint_default_fonts` is the same kind of payload (`NOTO_EMOJI_REGULAR` in `fonts.rs`), and its exclusive count is 0 because `eframe` is built with `default_fonts`. Inlining the Noto bytes does not remove the crate while that feature stays on. Low urgency next to the four items above.

## Owned crates that are worth writing

Ordered by tree win versus effort. A "win" of 0 means another crate still depends on it, so inlining the call does not shrink the resolve.

| Priority | Crate | What Ferrite calls | Slice | Exclusive | Difficulty | Why |
|---|---|---|---|---|---|---|
| 1 | `palette` 0.7 | `Oklch` → `Srgb` for CSV rainbow columns (`csv_viewer.rs` only) | Small | 9 | 2 | One conversion. A short Oklch matrix, or an HSL hue wheel, replaces it. |
| 2 | `font-kit` 0.14 | `select_best_match` to load bytes, and `all_families` for the font picker (`list_system_fonts` in `fonts.rs`) | Partial | 10 (closure 57) | 7 | Two operations: named family → TTF/TTC bytes (UI, CJK, emoji, terminal), and a sorted list of family names. On Windows the crate still pulls `dwrote` and `winapi` 0.3. Linux adds FreeType and fontconfig; macOS adds Core Text. The `windows` crate is already a direct dependency, so the Windows half can be DirectWrite or the font registry. Enumeration plus weight and TTC index is the real work. Best heavy-crate target after the feature cuts above. |
| 3 | `open` 5 | `open::that` for paths and URLs (8 files) | Small | 4 | 3 | `ShellExecute`, `xdg-open`, and `/usr/bin/open`. A tiny cross-platform helper. |
| 4 | `clap` 4 | One `Parser` derive in `main.rs`: paths, `--log-level`, `--new-instance` | Small | 0 today | 2 | Exclusive is 0 only because comrak's default `cli` feature also depends on clap. After that feature is off, the derive stack (`clap_derive`, `clap_builder`) is ours. A hand-rolled argv parse covers three flags. |
| 5 | `env_logger` 0.11 | `Builder` in `main.rs` | Small | 4 | 2 | `log` stays. The facade is what 62 files call (`debug` / `info` / `warn` / `error`). The env logger is a filter plus stderr. |
| 6 | `sys-locale` 0.3 | `get_locale()` in settings and PDF options | Small | 1 | 2 | `GetUserDefaultLocaleName` and `LANG`. |
| 7 | `ctrlc` 3 | `set_handler` once in `main.rs` | Small | 2 | 3 | Console control handler. Small, and only one call site. |
| 8 | `dirs` 5 | `config_dir` and `home_dir` (3 call sites) | Small | 3 | 3 | Known folders. Windows can use the `windows` crate we already link. |
| 9 | `embed-resource` 2.4 | `compile(app.rc)` in `build.rs` | Small | 4 (closure 42) | 4 | FrameWork already notes a tiny `rc.exe` helper. Windows-only build dep. |
| 10 | `fuzzy-matcher` 0.3 | `SkimMatcherV2` in the command palette and quick switcher | Small | 2 | 3 | A basic subsequence score is enough. Skim's ranking is nicer. Small tree either way. |
| 11 | `chrono` 0.4 | `Local::now`, `format`, `to_rfc3339`, `Duration`, `Utc::from_timestamp` (snippets, corrupt-config stamp, frontmatter, file times) | Small | 4 (closure 47) | 4 | Local offset and RFC3339 are the whole job. Most of the closure is shared (`wasm-bindgen`, `iana-time-zone`). Owning it drops about 4 names. |
| 12 | `git2` 0.19 | One module, `src/vcs/git.rs`: `Repository::discover`, `head`, `status_file`, ignore check, index lookup. `default-features = false` already. | Partial | 4 (closure 52) | 4 as a `git` wrapper, 10 as libgit2 | `libgit2-sys` 0.17 (libgit2 1.8.1) is in the Windows tree. A porcelain parser (`git status --porcelain`, `git rev-parse`) covers this module and deletes the C library. Status edge cases (renames, conflicts, assume-unchanged) are why this is a 4 and not a 2. Rewriting libgit2 is out of scope. |

Lower than they look:

| Crate | Slice | Exclusive | Difficulty | Why it waits |
|---|---|---|---|---|
| `slug` 0.1 | `slugify` for TOC anchors, one file | 0 | 2 | Comrak depends on `slug` with no feature flag. Inlining `slugify` does not remove the crate. |
| `walkdir` 2 | `WalkDir` in the workspace index and LSP detection | 0 | 3 | `syntect` and `font-kit` also depend on it. A `read_dir` walker is easy and does not shrink the tree until those leave. |
| `blake3` 1.5 | `hash` / `Hasher` for mermaid, markdown, CSV, and tree caches (7 files) | 2 | 8 | The call is one function. The algorithm is the crate. `DefaultHasher` would change cache keys and is a weaker hash. Keep it. |
| `csv` 1.3 | `ReaderBuilder`, `WriterBuilder`, `ByteRecord` in the CSV viewer | 2 | 5 | Quotes, newlines in fields, and lazy row reads are the viewer. The crate is already small. |
| `toml` 0.8 | Parse and write the TOML tree viewer only | 0 | 6 | Other crates already pull a TOML parser. Ours would not leave the resolve. |
| `ureq` 2 | `ureq::get` for the GitHub release check and one video thumbnail. Features `tls` + `json`, default features off, so rustls and no gzip. | 9 (closure 72) | 6 | Rustls plus webpki-roots is the whole cost. A WinHTTP client would drop it on Windows and leave Linux/macOS to solve again. Keep until the update check is the last HTTP call we care about. |
| `url` 2 | `url::Url` for video embeds | 0 | 6 | Shared, and URL parsing is a spec. |
| `regex` 1 | `Regex`, `RegexBuilder`, `escape` in find/replace, search-in-files, spellcheck, terminal prompt validation, settings, HTML export (7 files) | 0 | 9 | Comrak and rust-i18n also depend on it. |
| `serde` + `serde_json` | Derives on settings, session, snippets, export options. `serde_json::Value` for config and a few protocols. | 0 | 9 | This is the persistence format. |
| `serde_norway` 0.9 | YAML tree viewer, mermaid frontmatter, spellcheck, settings. `Value` read and write. | 2 | 7 | YAML is the feature. `rust-i18n` still pulls `serde_yml` on its own. Replacing our crate does not remove that copy. Already documented in the serde-yaml prompt. |
| `rust-i18n` 3 | `t!` 1111 times across 47 files, plus `set_locale` | 19 (closure 67) | 5 | A `t!` macro over the locale YAML we already ship is plausible later. It is a migration across the UI, and it is how `serde_yml` enters the lock. |
| `notify` 6 | `RecommendedWatcher`, recursive, 500 ms poll interval, in `workspaces/watcher.rs` only | 8 (closure 31) | 8 | One call site, three backends (ReadDirectoryChangesW, inotify, FSEvents). The 6.1 default backends are load-bearing. Polling froze folder open. Stay on 6 until the planned 8.2 bump. |
| `rfd` 0.14 | `FileDialog` for open, save, and a terminal path (3 files) | 20 (closure 164) | 7 | The dialog is the OS dialog. A Windows `IFileDialog` wrapper fits `ferrowinbase` later. Linux (portals / GTK) and macOS (Cocoa) remain. |
| `arboard` 3 | `Clipboard` text, `get_image` for paste, `set_html` for export, and Linux primary selection (`wayland-data-control`) | 0 (closure 116) | 7 | Image bytes, HTML, and Wayland data-control are why the closure is large. `ferrowinbase` may grow a string clipboard later. That does not cover PNG paste or HTML. |
| `image` 0.25 | `load_from_memory` and one PNG encode. Features already limited to png, jpeg, gif, webp, bmp. | 0 (closure 38) | 8 | `eframe` and `hayro` also depend on `image`. The decoders are the crate. |

## Keep

These are the feature, or they are data tables and FFI bindings we would be maintaining ourselves.

### GUI

`egui` 0.34 is the UI. 126 files, about 86 top-level types (`Ui`, `Response`, `Galley`, `TextEdit`, layout, input). `eframe` 0.34 is the process: `run_native`, `NativeOptions`, glow, winit. Most of the 74 `eframe::` files are `eframe::egui`. Features are already cut to accesskit, default fonts, glow, wayland, and x11. wgpu is off on purpose (the `windows` crate duplication noted in `Cargo.toml`).

Replacing this with `ferrowinui` is a different application. `ferrowinui` is a Windows pixmap toolkit for tray tools. It has no text editor, no docking, no shaders, and no Linux or macOS backend. FrameWork already says to wait until that widget API has stopped moving. Difficulty 10.

`epaint` is not a direct dependency. `[patch.crates-io]` points at `vendor/epaint` so U+FE0E and U+FE0F have zero advance (`docs/technical/platform/emoji-rendering-limitation.md`). Keep the patch.

`harfrust` 0.5.2 is pinned in `src/editor/ferrite/shaping.rs` (`FontRef`, `ShaperData`, `UnicodeBuffer`). Shaping is the difference between a rope of chars and a line that lays out correctly. Difficulty 10.

`unicode-script`, `unicode-segmentation`, and `unicode-width` are one trait each (shaping, grapheme caret, terminal columns, spellcheck words). They are Unicode data. Exclusive 0 or 1. Difficulty 6 to carry the tables, for no tree win.

### Editor and Markdown

`ropey` is the document. `TextBuffer` in `src/editor/ferrite/buffer.rs` uses insert, remove, chunks, and the line/char/byte index family. That is most of the crate. Exclusive 2. A correct rope is difficulty 7, and the large-file work depends on this one. The planned editor crate should depend on ropey.

`comrak` 0.22 is the CommonMark/GFM parser. `src/markdown/parser.rs` walks the AST (tables, tasks, footnotes, front matter, strikethrough). Export parses again. Slice is "most of the library, none of the CLI". Difficulty 9. Shrink the features. Keep the parser.

`syntect` 5 and `two-face` 0.5 load Sublime grammars and themes (`syntax.rs`, HTML export). Two-face is `extra_newlines()` plus `theme::extra()`. The grammar corpus is the product. Difficulty 8. Switch the regex engine. Keep the crates. Dropping `two-face` and checking in a smaller syntax pack would remove one direct crate (exclusive 1) and shrink the binary. Ferrite took two-face specifically for PowerShell, TypeScript, and the extra themes, so that cut is a product choice about which languages stay highlighted, not a free deletion.

`spellbook` 0.4.2 is `Dictionary::new(aff, dic)` on a worker. Hunspell affix rules are the crate. Exclusive 1. Difficulty 8.

`encoding_rs` and `chardetng` detect and decode files on open (`state.rs`), and spellcheck uses `WINDOWS_1252` when an affix file says so. Difficulty 9 and 6. `encoding_rs` is shared (exclusive 0). Keep both.

### Math and PDF

`pulldown-latex`, `formulary` (`default-features = false`), `skrifa`, and `tiny-skia` are used together in `src/markdown/math.rs`: TeX → MathML → layout → glyph outlines → pixmap. That is the whole preview path. `formulary` was already limited so we do not compile a second harfrust. Difficulty 9 for any one of them.

`hayro` 0.5 renders PDF pages through `hayro_interpret` and `vello_cpu` (`central_panel.rs`, open path in `state.rs`). Exclusive 11, closure 85. Difficulty 10.

`krilla` 0.7 writes PDF (`export/pdf/`: `Document`, pages, text, paths, links, fonts). Features `simple-text` and `raster-images` match that. Difficulty 10. `krilla-svg` waits for PDF Phase 4 and should leave the default build until then. `tiny-skia` is the math pixmap in `math.rs`. `krilla-svg` also depends on it, which is why its exclusive count is 0 today. After `krilla-svg` leaves the default build, math is what keeps `tiny-skia`.

### Terminal, WebView, OS

`portable-pty` (`native_pty_system`, `CommandBuilder`, `PtyPair`) and `vte` (`Perform` in `terminal/handler.rs`, plus ANSI in markdown) are the terminal. Exclusive 13 and 2. ConPTY and a VT500 parser are difficulty 8. Keep.

`wry` 0.55 builds the video WebView (`WebViewBuilder`, child rect, custom protocol). `gtk` / `gdkx11` exist so Linux can `gtk::init` and pump WebKit, because winit does not. Difficulty 10. The embed origin work is already hard with this stack. A from-scratch WebView is a browser.

`windows` 0.61 is our own FFI: single-instance process handle, WebView subclassing, keyboard state, GDI regions, terminal and code-execution helpers. The crate is the binding generator. Replacing it means writing the same `extern` blocks by hand. Keep it, and use it when we retire `font-kit` and `dirs` on Windows.

`mimalloc` (Windows) and `tikv-jemallocator` (Unix) are the global allocator behind `high-perf-alloc`, including `mi_collect` after large closes. Difficulty 10. Keep.

`tempfile` is tests only. Keep.

## Full list

Every direct dependency, one row. Exclusive is the all-target figure from the section above.

| Crate | Files | Slice | Exclusive | Difficulty | Verdict |
|---|---:|---|---:|---:|---|
| `egui` 0.34 | 126 | All | 0 (inside eframe) | 10 | Keep |
| `eframe` 0.34 | 74 | Most of the app shell | 103 | 10 | Keep. Features already trimmed to glow. |
| `epaint` (patched) | 8 direct | Patch is two variation selectors | — | 10 | Keep the vendor patch |
| `egui-phosphor` 0.12 | 3 | Font registration | 1 | 2 | Later: vendor the TTF |
| `epaint_default_fonts` 0.34 | 1 | Noto Emoji bytes | 0 | 2 | Keep while `eframe` has `default_fonts` |
| `harfrust` 0.5.2 | 1 | Shaping buffer | 1 | 10 | Keep |
| `unicode-script` 0.5 | 2 | `UnicodeScript` | 0 | 6 | Keep |
| `unicode-segmentation` 1.11 | 2 | Graphemes | 0 | 6 | Keep |
| `unicode-width` 0.1 | 1 | Terminal column width | 0 | 6 | Keep |
| `font-kit` 0.14 | 1 | Load by name, list families | 10 | 7 | Own, second |
| `comrak` 0.22 | 4 | Parser and HTML adapter | 13 | 9 | Shrink defaults, keep parser |
| `syntect` 5.1 | 2 | Highlight lines | 0 | 8 | Keep. Move off `regex-onig`. |
| `two-face` 0.5 | 1 | Extra grammars and themes | 1 | 8 | Keep. Match syntect's regex engine. |
| `ropey` 1.6 | 3 | The text buffer | 2 | 7 | Keep. Editor crate should depend on it. |
| `spellbook` 0.4.2 | 1 | `Dictionary::new` | 1 | 8 | Keep |
| `encoding_rs` 0.8 | 2 | Decode on open | 0 | 9 | Keep |
| `chardetng` 0.1 | 1 | `EncodingDetector` | 1 | 6 | Keep |
| `slug` 0.1 | 1 | `slugify` | 0 | 2 | Keep until comrak drops it |
| `pulldown-latex` 0.8 | 1 | TeX → MathML | 1 | 9 | Keep |
| `formulary` 0.3 | 1 | Math layout | 2 | 9 | Keep |
| `skrifa` 0.46 | 1 | Glyph outlines | 0 | 9 | Keep |
| `tiny-skia` 0.11 | 1 | Math pixmap | 0 | 8 | Keep. Shared with `krilla-svg` until that crate is gated. |
| `hayro` 0.5 | 2 | PDF raster | 11 | 10 | Keep |
| `krilla` 0.7 | 3 | PDF write | 0 | 10 | Keep |
| `krilla-svg` 0.7 | 0 | PDF Phase 4 only | 18 | — | Off the default build until that phase |
| `csv` 1.3 | 2 | Read and write records | 2 | 5 | Keep |
| `image` 0.25 | 5 | Decode, encode PNG | 0 | 8 | Keep. Features already limited. |
| `palette` 0.7 | 1 | Oklch rainbow | 9 | 2 | Own |
| `blake3` 1.5 | 7 | Cache hash | 2 | 8 | Keep |
| `rfd` 0.14 | 3 | File dialogs | 20 | 7 | Keep for now |
| `arboard` 3 | 5 | Text, image, HTML, primary | 0 | 7 | Keep |
| `wry` 0.55 | 2 | Video WebView | 36 | 10 | Keep |
| `gtk` 0.18 | 1 | Linux WebKit pump | 0 | 8 | Keep, Linux only |
| `gdkx11` 0.18 | 1 | X11 display for that pump | 0 | 8 | Keep, Linux only |
| `windows` 0.61 | 7 | Win32 calls we wrote | 0 | 4 to extend, 8 to replace | Keep and reuse |
| `open` 5 | 8 | `open::that` | 4 | 3 | Own |
| `dirs` 5 | 3 | Config dir, home dir | 3 | 3 | Own |
| `notify` 6.1 | 1 | Recursive watcher | 8 | 8 | Keep. Bump to 8.2 later, not a rewrite. |
| `portable-pty` 0.8 | 1 | PTY spawn | 13 | 8 | Keep |
| `vte` 0.13 | 3 | ANSI parser | 2 | 8 | Keep |
| `ctrlc` 3.5 | 1 | Ctrl+C handler | 2 | 3 | Own, low urgency |
| `mimalloc` 0.1 | 1 | Windows allocator | 2 | 10 | Keep |
| `tikv-jemallocator` 0.6 | 1 | Unix allocator | 2 | 10 | Keep |
| `sys-locale` 0.3 | 2 | `get_locale` | 1 | 2 | Own |
| `embed-resource` 2.4 | build.rs | Windows icon | 4 | 4 | Own when the rc helper is shared |
| `serde` 1 | 17 | Derives | 0 | 9 | Keep |
| `serde_json` 1 | 17 | Config and values | 0 | 8 | Keep |
| `serde_norway` 0.9 | 5 | YAML values | 2 | 7 | Keep |
| `toml` 0.8 | 1 | TOML tree viewer | 0 | 6 | Keep |
| `regex` 1 | 7 | Search and validation | 0 | 9 | Keep |
| `clap` 4 | 1 | Three CLI flags | 0 until comrak CLI is off | 2 | Own after the comrak feature cut |
| `log` 0.4 | 62 | Logging macros | 0 | 3 | Keep the facade |
| `env_logger` 0.11 | 2 | Process logger | 4 | 2 | Own |
| `walkdir` 2 | 2 | Recursive directory walk | 0 | 3 | Keep until font-kit and syntect go |
| `fuzzy-matcher` 0.3 | 2 | Palette and quick switcher | 2 | 3 | Own, low urgency |
| `git2` 0.19 | 1 | Status, branch, discover | 4 | 4 via `git` CLI | Own a porcelain wrapper if libgit2 has to go |
| `chrono` 0.4 | 4 | Local time format | 4 | 4 | Own only after the cheap wins |
| `url` 2 | 3 | Video URLs | 0 | 6 | Keep |
| `ureq` 2 | 2 | Two HTTPS GETs | 9 | 6 | Keep |
| `rust-i18n` 3 | 47 | `t!` | 19 | 5 | Keep for now |
| `tokio` 1.49 | 2 | Echo worker, feature off | not in default resolve | 7 | Leave gated |
| `poll-promise` 0.3 | 0 | Unused | not in default resolve | — | Drop from `Cargo.toml` |
| `tempfile` 3 | tests | Temp dirs | dev-only | 3 | Keep |

## What this means for the crate collection

FrameWork (`G:\DEV\FrameWork`) is a zero-dependency workspace. `ferrowinbase` and `ferrowinui` are Windows tray-app kits. Two Ferrite extractions are already named there and are separate from this audit:

- The Mermaid renderer under `src/markdown/mermaid/` becomes its own crate. It will still sit on egui (and `blake3` for the cache). Moving it does not shrink Ferrite's third-party tree. The app would depend on the new crate instead of compiling that module.
- `FerriteEditor` under `src/editor/ferrite/` becomes its own crate. It will still sit on ropey, egui, and harfrust.

New crates from this audit fit that workspace when they have no third-party dependencies of their own: palette's color conversion, `open`, `dirs`, `sys-locale`, a stderr logger, a three-flag argv parser, and later a font lookup that talks to the OS directly. `git` porcelain output is the same kind of crate if we accept a system `git`. PDF, CommonMark, the rope, the GUI, the WebView, and the PTY do not belong in that zero-dependency set.

A practical order:

1. Take `krilla-svg` off the default build until PDF Phase 4. Delete `poll-promise`. Turn off comrak's default features.
2. Switch syntect and two-face to fancy-regex and check highlighting.
3. Replace `palette`, then `open`, `sys-locale`, `env_logger`, and `clap`.
4. Replace `font-kit` with OS font lookup, Windows first, reusing the `windows` crate.
5. Replace `git2` with a porcelain wrapper only if removing libgit2 is worth the status-edge-case work.
6. Extract Mermaid and the editor when their APIs are stable. Leave egui, ropey, comrak, PDF, wry, and the terminal crates in place.
