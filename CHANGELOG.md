# Changelog

All notable changes to Ferrite will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

On `0.3.2-experimental`. Not in the v0.3.1 tag.

**Dependency cuts (ships in v0.3.2):** removed `krilla-svg`, `poll-promise`, `palette`, `open`, `dirs`, `sys-locale`, `ctrlc`, `env_logger`, `clap`, and `font-kit`; set `comrak` `default-features = false`. Links, the config directory, the font list, preview, PDF, math, CLI flags, and CSV rainbow colors behave as before. Follow-ups (`syntect`/`two-face` on fancy-regex, `git2` → porcelain) stay open — [`prd-dependency-cuts.md`](docs/ai-workflow/prds/prd-dependency-cuts.md).

### Task 15 — Confirm removed crates are absent from the resolved tree

- Ran the PRD `cargo tree -i` gate for all ten crate names on the default host (empty trees); `cargo check` succeeds. Documented the check in [`dependency-cuts-tree-gate.md`](docs/technical/planning/dependency-cuts-tree-gate.md).

### Task 14 — Record the crate-cut slice in ROADMAP, CHANGELOG, and the assessment

- Checked the PRD slice boxes in `ROADMAP.md` (left syntect/fancy-regex and `git2` open), added the Unreleased summary above, a **Status** line in [`dependency-replacement-assessment.md`](docs/technical/planning/dependency-replacement-assessment.md), and [`dependency-cuts-slice-record.md`](docs/technical/planning/dependency-cuts-slice-record.md) for where slice completion lives.

### Task 13 — Load a named family face and remove font-kit

- System font listing and loading now use `platform::system_fonts` (Regular, then weight 400, then the first face). `font-kit` is removed. See [`system-fonts.md`](docs/technical/platform/system-fonts.md).

### Task 12 — List installed font families from platform font directories

- Added `src/platform/system_fonts.rs` to walk OS font folders, read family names with the name-table parser, and cache the filtered sorted list. Loading a face still went through `font-kit` until task 13. See [`system-fonts.md`](docs/technical/platform/system-fonts.md).

### Task 11 — Read OpenType name IDs and weight from font file bytes

- Added `src/platform/font_name.rs` to read typographic family and subfamily plus `OS/2` weight from TTF/OTF/TTC bytes, including collection face indexes. Parse failures return `FontNameError`. See [`font-name-table.md`](docs/technical/platform/font-name-table.md).

### Task 10 — Wire the in-tree logger and CLI in main and drop env_logger and clap

- `main` uses `cli::parse_args` / `resolve_cli_from_args` and `logging::init`; direct `clap` and `env_logger` dependencies removed from `Cargo.toml`. See [`cli-parser.md`](docs/technical/config/cli-parser.md) and [`stderr-logger.md`](docs/technical/config/stderr-logger.md).

### Task 9 — Parse Ferrite CLI flags without clap

- Added `src/cli.rs` with `parse_args`, `CliRequest` (run / help / version), and clap-compatible one-line `CliError` messages; table-driven `cargo test cli`. See [`cli-parser.md`](docs/technical/config/cli-parser.md).

### Task 8 — Add a stderr log::Log implementation that does not read RUST_LOG

- Added `src/logging.rs` with `FerriteLogger`, `init`, and test-only `record_enabled` / `write_record`; one-line stderr format without timestamps. See [`stderr-logger.md`](docs/technical/config/stderr-logger.md).

### Task 7 — Replace ctrlc with a console Ctrl+C ignore handler

- Startup now calls `platform::ignore_ctrl_c` in `src/platform/console_interrupt.rs` (Windows handles only `CTRL_C_EVENT`; Unix ignores `SIGINT`, not `SIGTERM`). The `ctrlc` dependency is removed. See [`console-interrupt.md`](docs/technical/platform/console-interrupt.md).

### Task 6 — Replace sys-locale with GetUserDefaultLocaleName and env reader

- First-run language and PDF page-size defaults now use `platform::get_locale` in `src/platform/system_locale.rs` (Windows `GetUserDefaultLocaleName`; Unix `LC_ALL` / `LC_MESSAGES` / `LANG` with codeset/modifier stripping and `_` → `-`). The `sys-locale` dependency is removed. See [`system-locale.md`](docs/technical/platform/system-locale.md).

### Task 5 — Replace dirs with config_dir and home_dir helpers

- Config, file-dialog, and terminal paths now use `platform::config_dir` and `platform::home_dir` in `src/platform/known_paths.rs` (`APPDATA` / `XDG_CONFIG_HOME` / home env vars, same rules as `dirs` 5). The direct `dirs` dependency is removed. See [`known-paths.md`](docs/technical/platform/known-paths.md).

### Task 4 — Replace the open crate with ShellExecuteW and xdg-open

- Paths and URLs now open through `platform::open_that` (`ShellExecuteW` on Windows, `xdg-open` on Linux, `/usr/bin/open` on macOS) and return without waiting on the handler. The `open` crate is removed. See [`os-open-target.md`](docs/technical/platform/os-open-target.md).

### Task 3 — Replace palette with an in-tree Oklch to sRGB conversion

- CSV rainbow column tints now use `oklch_to_linear_srgb` in `src/util/oklch.rs` (OKLCH → OKLab → LMS → linear sRGB, then sRGB encoding to `Color32`). The 24 existing colors stay within one channel of the palette 0.7 values, and the `palette` crate is removed. See [`csv-rainbow-oklch.md`](docs/technical/viewers/csv-rainbow-oklch.md).

### Task 2 — Disable comrak default features while keeping the parser

- Set **`comrak = { version = "0.22", default-features = false }`** so the parser stays but **`cli`** and **`syntect`** default features are off; **`clap`** is no longer pulled in via comrak. Preview, HTML export (`SyntaxHighlighterAdapter` + Ferrite’s syntect/two-face), and PDF parse paths are unchanged. Unit test **`comrak_minimal_features_html_export_gfm_and_syntax`** guards GFM table, task list, footnote, and highlighted fences.

### Task 1 — Remove unused krilla-svg and poll-promise dependencies

- Dropped **`krilla-svg`** and **`poll-promise`** from `Cargo.toml` and refreshed the lockfile so default builds no longer resolve `resvg`/`usvg` for unused SVG PDF plumbing. PDF export still uses **`krilla`**; math preview still uses **`tiny-skia`**. Optional **`async-workers`** now enables only **`tokio`** (feature remains off by default).

### Added

- **Math preview** ([#191](https://github.com/OlaProeis/Ferrite/issues/191)) — Rendered and Split draw `$...$` inline and `$$...$$` as a centered display formula. The file stays LaTeX. Raw view and the Split raw pane show the dollars. Settings → Editor → **Render math** (on by default) paints the delimited source instead. A formula the renderer rejects stays visible as that source. HTML and PDF export still keep the dollars as text.
- **Open with system default** ([#142](https://github.com/OlaProeis/Ferrite/issues/142), [PR #205](https://github.com/OlaProeis/Ferrite/pull/205)) — Right-click a file in the workspace tree and choose **Open with system default** to launch it in the OS default app, including files Ferrite can edit. A normal click still opens the file in Ferrite, and the folder menu does not show the action. Thanks [@SeanShaffer88](https://github.com/SeanShaffer88).

### Fixed

- **Check for Updates** ([#212](https://github.com/OlaProeis/Ferrite/issues/212)) — Ferrite now recognizes four-part hotfix tags such as `v0.2.6.1` as newer than `0.2.6`.
- **Raw editor line height** ([PR #204](https://github.com/OlaProeis/Ferrite/pull/204)) — Caret, selection, and line spacing follow the font's row height instead of a fixed 20px, so wrapped and unwrapped lines match and a larger font no longer overflows its row. Thanks [@AnneTheAgile](https://github.com/AnneTheAgile).
- **Raw editor arrows, paging, and scrollbar** ([PR #203](https://github.com/OlaProeis/Ferrite/pull/203)) — Up on the first line and Down on the last line move to the line edges. Page Up/Down keep the caret on the same screen row. Arrow keys keep two lines of context. The scrollbar stays visible by default; Settings → Editor → **Always Show Scrollbar** restores the hover-only fade. Thanks [@AnneTheAgile](https://github.com/AnneTheAgile).
- **Raw word wrap Up/Down** — With word wrap on, Up and Down move one visual row and keep the caret's pixel column. A short row no longer pulls the caret sideways, and Down from the left edge of a wrapped line reaches the next row. Left, Right, Home, End, a click, or typing starts a new column. See [`word-wrap.md`](docs/technical/editor/word-wrap.md).

### Changed

- **Large-file memory** — A file at or above 1 MB lives in one rope (`Tab.document`). The raw editor shares that rope. Save, export, and an explicit copy still build a `String` and drop it. Large CSV, TSV, image, and PDF files skip the full-file fold and outline scans. Opening a large file asks mimalloc to return the decode buffers once, after the first frame. Snippet expansion reads the caret line instead of copying the file every frame (that copy was what kept commit near 400 MB after the purge). Release, Windows, `test_md/very_large_test_data.csv` (86 MB), about 10 seconds after launch: about 184 MB working set and 211 MB private with the file open, about 90 MB above an empty window (outline panel on: about 185 MB / 209 MB). Not 1× the file. See [`architecture.md`](docs/technical/editor/architecture.md).
- **YAML parser (`serde_yaml` 0.9 → `serde_norway` 0.9.42)** — Replaced the abandoned `serde_yaml` crate. Frontmatter key order, the YAML tree viewer, Mermaid diagram titles, and locale files parse the same way. `rust-i18n` still brings its own `serde_yml`; that dependency is unchanged.
- **Fewer third-party crates** — Same behavior as the summary at the top of this section. PDF export still uses `krilla` (`krilla-svg` returns with PDF Phase 4). Math preview still uses `tiny-skia`. Highlighting still uses Ferrite’s syntect/two-face. `log` stays.

### Documentation

- **Third-party crate assessment** — A Windows build compiled about 541 crates before this cut. The write-up records what Ferrite calls, how many crate names leave the tree if that one dependency goes, and which slices are small enough to own. The first slice in that write-up is the dependency-cuts summary above; `Cargo.toml` no longer names those crates. Follow-ups in the assessment (syntect/two-face on fancy-regex, `git2` → porcelain, and the lower-priority owned crates) are not in this release. Full table: [`dependency-replacement-assessment.md`](docs/technical/planning/dependency-replacement-assessment.md). Related: [`prd-dependency-cuts.md`](docs/ai-workflow/prds/prd-dependency-cuts.md), [`ferro-packs.md`](../FrameWork/docs/ferro-packs.md) (editor and Mermaid extractions, and why egui stays), [`pdf-export-pipeline.md`](docs/technical/planning/pdf-export-pipeline.md), [`pdf-export.md`](docs/technical/viewers/pdf-export.md) (Phase 4 is why `krilla-svg` was added; it is out of the tree until that phase), [`serde-yaml-replacement.md`](docs/ai-workflow/prompts/serde-yaml-replacement.md), [`notify-8-upgrade.md`](docs/ai-workflow/prompts/notify-8-upgrade.md).

## [0.3.1] - 2026-11-11

### Added

#### Platform verification (carry-over gates)
- **v0.3.0 regression matrix re-run** — Documented outcomes for carry-over release gates in [`v0.3.0-regression-matrix.md`](docs/technical/platform/v0.3.0-regression-matrix.md). **Windows borderless ([#112](https://github.com/OlaProeis/Ferrite/issues/112)):** WIN-1…WIN-7 pass on Win11 with egui 0.34.2; Intel-iGPU WIN-8 row still blank (needs dedicated hardware). **Ubuntu Wayland keyboard ([#106](https://github.com/OlaProeis/Ferrite/issues/106), KBD-8):** not yet verified on Ubuntu 24.04 Wayland — issue stays open; `WAYLAND_DISPLAY= ferrite` workaround remains documented for affected builds. **macOS Sonoma keyboard ([#111](https://github.com/OlaProeis/Ferrite/issues/111), KBD-9):** not yet verified on Sonoma hardware — issue stays open.

#### Video embeds ([#119](https://github.com/OlaProeis/Ferrite/issues/119))
- **Video embed parsing** — Explicit `{{video URL}}` syntax → `VideoEmbed` AST node with allowlist and round-trip `source_text`. See [`video-embed-parsing.md`](docs/technical/markdown/video-embed-parsing.md).
- **Trusted YouTube playback** — wry child WebView overlay on the rendered preview rect for allowlisted hosts. The WebView loads a local **relay page** (`ferrite-video://localhost/embed?v=…`) that hosts a `youtube-nocookie.com` iframe with a valid embed origin — YouTube rejects top-level `/embed/` navigation (Error 153). Mandatory thumbnail + play-overlay fallback when WebView creation/positioning fails or the embed scrolls off-screen. Untrusted hosts never receive a WebView. See [`video-embeds.md`](docs/technical/markdown/video-embeds.md), [`video-embed-rendering.md`](docs/technical/markdown/video-embed-rendering.md).

#### Mermaid — second wave
- **Git graph rewrite** — Full core Mermaid `gitGraph` grammar (tags, branch types, cherry-pick, LR/TB), horizontal lane layout, and native egui rendering. See [`git-graph-parser.md`](docs/technical/mermaid/git-graph-parser.md), [`git-graph-layout.md`](docs/technical/mermaid/git-graph-layout.md), [`git-graph-render.md`](docs/technical/mermaid/git-graph-render.md).
- **Flowchart `@pos` manual layout** — Parse `%% @pos <node_id> <x> <y>` hints; apply pixel overrides after Sugiyama layout. See [`flowchart-pos-hints.md`](docs/technical/mermaid/flowchart-pos-hints.md), [`manual-layout.md`](docs/technical/mermaid/manual-layout.md).
- **Flowchart FC-83b** — Strip leading `fa:fa-*` / `fab:fa-*` icon prefixes from node and edge labels (glyph not rendered). See [`flowchart-fa-labels.md`](docs/technical/mermaid/flowchart-fa-labels.md).
- **Flowchart `linkStyle interpolate basis`** — Catmull-Rom smooth curves on routed edge paths. See [`flowchart-linkstyle-interpolate.md`](docs/technical/mermaid/flowchart-linkstyle-interpolate.md).
- **mmdr evaluation spike** — Decision doc for `mermaid-rs-renderer` parser reuse: **partial-adopt** (parser frontend only; keep native egui rendering). See [`mmdr-evaluation.md`](docs/technical/mermaid/mmdr-evaluation.md).
- **Mermaid diagram popup viewer** — Click a rendered diagram (or its overlay popup button / Ctrl+Click) to open a large Ferrite-native zoom/pan viewer (`Scene`-based, Select / Hand interaction modes, zoom-in / zoom-out / reset controls, dark-mode aware). State lives in egui memory so no app-level plumbing is needed. See `src/ui/mermaid_popup.rs`. Thanks [@starSumi](https://github.com/starSumi) ([PR #158](https://github.com/OlaProeis/Ferrite/pull/158)).
- **Inline fit-to-pane scaling for Mermaid diagrams** ([#165](https://github.com/OlaProeis/Ferrite/issues/165)) — Wide diagrams auto-shrink to preview width; hover-revealed Fit/Native toggle per diagram block.
- **`sequenceDiagram` `autonumber` directive** ([#165](https://github.com/OlaProeis/Ferrite/issues/165)) — Configurable start/step counters on message arrows; `autonumber off` clears numbering, including part-way through a diagram (messages after it are unnumbered).
- **`linkStyle` index lists** — `linkStyle 0,1,2 interpolate basis` applies to every listed edge. A straight diagonal edge with `interpolate basis` is drawn as an S-curve along the flow axis; a collinear chain stays straight, as in Mermaid.js. See [`flowchart-linkstyle-interpolate.md`](docs/technical/mermaid/flowchart-linkstyle-interpolate.md).
- **Non-fatal Mermaid warnings** — A diagram with a recoverable problem (for example a `%% @pos` hint naming an unknown node) still renders and shows the warning instead of failing the whole block.

#### Multi-window ([#125](https://github.com/OlaProeis/Ferrite/issues/125))
- **New Window** — Second OS viewport with independent tab strip via `show_viewport_immediate`. Design: [`multi-window.md`](docs/technical/platform/multi-window.md); MVP: [`multi-window-implementation.md`](docs/technical/platform/multi-window-implementation.md).
- **Window-aware file opens** — Opens route to the focused document window; single-instance IPC forwards paths to the last-focused window. See [`multi-window-file-routing.md`](docs/technical/platform/multi-window-file-routing.md), [`single-instance.md`](docs/technical/platform/single-instance.md).
- **Session schema v2** — Multi-window geometry and per-window tab sets restore on startup; v1 sessions deserialize as a single window. See [`multi-window-session.md`](docs/technical/platform/multi-window-session.md).

#### GitHub HTML subset (Phases 1–2)
- **Phase 1 blocks** — `<div align>`, `<details>/<summary>`, `<br>` with sanitization and rendered collapse. See [`github-html-block-subset.md`](docs/technical/markdown/github-html-block-subset.md).
- **Phase 2 inline** — `<kbd>`, `<sup>`, `<sub>`, sized `<img width/height>`. Full tag list: [`github-html-subset.md`](docs/technical/markdown/github-html-subset.md).
- **Inline HTML in headings** — `<br>` and `<kbd>` inside ATX headings render as a line break and key text instead of a box glyph or dropped text (the `<kbd>` chip styling in headings follows in v0.3.2). See [`heading-inline-html-subset.md`](docs/technical/markdown/heading-inline-html-subset.md).

#### Tables & data viewers
- **GFM table column alignment ([#140](https://github.com/OlaProeis/Ferrite/issues/140))** — Rendered per-column left/center/right layout, toolbar alignment cycling, delimiter round-trip through rendered edit sessions. See [`gfm-table-column-alignment.md`](docs/technical/markdown/gfm-table-column-alignment.md).
- **Raw-mode GFM table column guides** — Display-only vertical pipe guides in the raw markdown editor; blake3 cache per table block; no source mutation. See [`raw-table-alignment.md`](docs/technical/editor/raw-table-alignment.md).
- **CSV rendered cell editing (MVP)** — Double-click to edit cells in the CSV/TSV Rendered view for small files; RFC 4180 serialization, undo integration, keyboard commit/cancel; **Tab / Shift+Tab and arrow keys move between cells** (shared `table_cell_nav` with GFM tables). Large lazy-parsed files still prompt to edit in Raw view. See [`csv-viewer.md`](docs/technical/viewers/csv-viewer.md).

#### Editor & preview UX
- **Tab strip context menu** ([#150](https://github.com/OlaProeis/Ferrite/pull/150)) — Right-click tab menu (New Tab, Close Tab, Copy Path, Reveal in Explorer); click vs drag sense split so context menu stays responsive during drag-reorder; file-path hover tooltip. Metadata-only `ActionRegistry` in `src/ui/action_registry.rs` (app owns side effects). Thanks [@starSumi](https://github.com/starSumi).
- **Outline tree visual polish** ([#151](https://github.com/OlaProeis/Ferrite/pull/151)) — Tree guide lines, node bullets, pill-style active highlight, semantic per-heading-type colors, richer item tooltip (`outline.item_tooltip`). Thanks [@starSumi](https://github.com/starSumi). See [`outline-panel.md`](docs/technical/ui/outline-panel.md).
- **Preview lock ([#144](https://github.com/OlaProeis/Ferrite/issues/144))** — Per-tab padlock overlay on preview panes; blocks WYSIWYG, CSV, and Tree mutations while the raw/split-left pane stays editable; persists across restart. See [`preview-lock.md`](docs/technical/ui/preview-lock.md), [`preview-lock-mode.md`](docs/technical/markdown/preview-lock-mode.md).
- **Word wrap toggle ([#145](https://github.com/OlaProeis/Ferrite/issues/145))** — **Alt+Z** / **Option+Z** flips persisted `settings.word_wrap`; command palette entry; toast when the active tab is in uniform-height mode (100K+ lines). See [`word-wrap.md`](docs/technical/editor/word-wrap.md) § User Toggle, [`keyboard-shortcuts.md`](docs/technical/ui/keyboard-shortcuts.md).
- **Rendered click-to-edit cursor precision** — Shared `FormattedBlockLayout` galley for paint + hit-test; per-block `layout_wrap_width` persistence. See [`rendered-edit-session-formatted-layout.md`](docs/technical/markdown/rendered-edit-session-formatted-layout.md).
- **External file open fallback ([#142](https://github.com/OlaProeis/Ferrite/issues/142))** — Binary/denylisted files open in the OS default app via `open::that` with a toast (`OpenResult`). See [`external-file-open-fallback.md`](docs/technical/files/external-file-open-fallback.md).
- **Open local markdown links in the file manager** ([#157](https://github.com/OlaProeis/Ferrite/pull/157)) — Clicking a local file/folder link in rendered/preview markdown now resolves the target relative to the document and reveals it in the OS file manager (path resolution centralized in `src/path_utils.rs`). Thanks [@starSumi](https://github.com/starSumi).
- **Markdown quick reference cheat sheet** — Ribbon **MD** button (markdown tabs only) opens a compact syntax + keyboard-shortcut reference overlay near the toolbar; shortcut rows deep-link into Settings → Keyboard (`open_keyboard_shortcut_settings`). See `src/ui/nav_buttons.rs` (`render_markdown_cheatsheet`), `src/ui/ribbon.rs`. Thanks [@starSumi](https://github.com/starSumi) ([PR #158](https://github.com/OlaProeis/Ferrite/pull/158)).
- **Ribbon "Back to previous tab" control** — Arrow button + `RibbonAction::PreviousTab` to jump back to the last-active tab. See `src/ui/ribbon.rs`. Thanks [@starSumi](https://github.com/starSumi) ([PR #158](https://github.com/OlaProeis/Ferrite/pull/158)).
- **Frontmatter properties card** ([PR #158](https://github.com/OlaProeis/Ferrite/pull/158)) — YAML frontmatter at the top of a document renders in Rendered/Split as a read-only properties panel (one row per key; booleans and list items as pills) instead of raw text. Editing stays in the Raw pane or the outline panel's FM tab. Thanks [@starSumi](https://github.com/starSumi).
- **Centered reading column outside Zen mode** ([PR #158](https://github.com/OlaProeis/Ferrite/pull/158)) — With a maximum line width configured, rendered content is centered in the pane in normal mode too, not only in Zen mode. Thanks [@starSumi](https://github.com/starSumi).
- **Open links without leaving the preview** — Ctrl/Cmd+click or middle-click on a link inside a paragraph, list item, or table cell opens the target (web links in the browser, local files and folders in the file manager) instead of switching the block to source; a plain click still edits. A failed open shows a toast. See [`formatted-link-open.md`](docs/technical/markdown/formatted-link-open.md).
- **Autolinks look like links** — Bare URLs and `<https://…>` autolinks get the same link colour and underline as `[text](url)` links in the rendered view. See [`autolink-rendered-styling.md`](docs/technical/markdown/autolink-rendered-styling.md).
- **Status bar position in Rendered view** — Ln/Col follows the caret while editing a rendered block instead of staying at Ln 1, Col 1.
- **Unicode-aware case-insensitive search** — Literal Find/Replace and Search in Files fold case per character, so `istanbul` matches `İstanbul`. Regex mode is unchanged and `ß` does not match `ss`. See [`unicode-casefold-literal-search.md`](docs/technical/editor/unicode-casefold-literal-search.md).
- **Reload from Disk** ([#149](https://github.com/OlaProeis/Ferrite/issues/149)) — **Ctrl+Shift+R**, command palette, and ribbon save dropdown replace the active tab with the on-disk file; dirty tabs prompt before discard; untitled tabs toast. Reuses `apply_external_disk_reload`. See [`reload-from-disk.md`](docs/technical/files/reload-from-disk.md).
- **Tab / Shift+Tab indent and outdent in Raw editor** ([#177](https://github.com/OlaProeis/Ferrite/issues/177)) — Any non-empty selection (single- or multi-line) indents or outdents its lines one step and never replaces the selected text; **Shift+Tab** removes one leading hard tab before falling back to spaces; an empty caret inserts spaces or `\t` per **Use spaces for Tab** / tab size settings. Multi-cursor aware; Tab no longer moves focus to other widgets. Tab on a Rendered list item is not implemented yet (→ v0.3.2). See [`indent-selection.md`](docs/technical/editor/indent-selection.md).
- **Emoji font fallback for document text** ([#168](https://github.com/OlaProeis/Ferrite/issues/168)) — OS emoji fonts (Segoe UI Emoji / Apple Color Emoji / Noto Color Emoji) register as Proportional and Monospace fallbacks so Unicode emoji in Raw and Rendered render instead of tofu; Phosphor UI icons unchanged; skips gracefully when missing. See [`emoji-font-fallback.md`](docs/technical/ui/emoji-font-fallback.md).
- **Paste clipboard images into local assets** ([#164](https://github.com/OlaProeis/Ferrite/issues/164)) — Ctrl/Cmd+V (or raw context-menu Paste) with OS image bytes saves a PNG under the document’s `./assets/` folder and inserts `![](assets/…)`; undo removes the markdown insert; text paste and image-URL smart-paste unchanged; remote `https://` images are not fetched. See [`clipboard-image-paste.md`](docs/technical/markdown/clipboard-image-paste.md), [`smart-paste.md`](docs/technical/markdown/smart-paste.md).
- **Separate Rendered-view font** ([#176](https://github.com/OlaProeis/Ferrite/issues/176)) — Settings → Appearance: **Rendered view font** with a **Same as editor** toggle (`rendered_font_family: None` keeps the previous single-font behaviour). Custom system fonts register as `custom:<name>` so Raw and Rendered can use different faces; CJK/emoji fallbacks are inherited. See [`rendered-raw-fonts.md`](docs/technical/ui/rendered-raw-fonts.md).
- **Terminal font picker and Nerd Font symbol fallback** ([#185](https://github.com/OlaProeis/Ferrite/issues/185)) — Settings → Terminal: optional system font (`terminal_font_family`; default JetBrains Mono). Private-use / Powerline glyphs in PTY output lazily load a Nerd Font fallback onto Monospace and `ferrite-terminal`; cell painting is clipped so wide glyphs stay in-grid. Missing Nerd Fonts stay as boxes with one debug log and no toast.
- **Linux middle-click primary-selection paste** ([#183](https://github.com/OlaProeis/Ferrite/issues/183)) — On Linux, selecting text in the raw editor publishes the X11/Wayland primary selection (150 ms debounce); middle-click inserts it at the click position as one undo step. Settings → Editor toggle (default on). No-op on Windows/macOS; rendered view, tab strip, and terminal middle-click are unchanged.
- **Spellcheck** ([#184](https://github.com/OlaProeis/Ferrite/issues/184)) — Off by default, English bundled, raw editor. Settings → Editor toggle plus language / extra dictionary folder / ignore flags; dotted Hint squiggles (capped at 300 nearest the viewport); context-menu suggestions, add-to-dictionary, and session ignore; status bar shows “Loading dictionary…” until the worker is ready.

#### Settings redesign (search-first)
- **Instant settings search** — Search bar at the top of the Settings tab filters every setting as you type, matching localized labels plus English keyword synonyms (e.g. "zoom" finds Font Size, "lang" finds Language). Individual **keyboard shortcut names are searchable too** — typing "bold" surfaces the Bold binding row. **Ctrl+F** focuses the search field while the tab is active; **Esc** clears it.
- **Category filter chips** — The sidebar section list is replaced by single-select toggle chips (**All / Appearance / Editor / Files / Keyboard / Terminal**). While searching, each chip shows its live match count and an active chip scopes the search to that category.
- **Recently Changed + Essentials default view** — With no search or chip active, the tab shows up to 8 recently changed settings (persisted across restarts via `recently_changed_settings` in `settings.json`) followed by the same "Essentials" the Welcome screen offers (theme, accent color, language, view mode, font size, word wrap, line numbers, minimap, brackets, auto-save, …). Both sections disappear as soon as a query or chip is active.
- **About as a corner button** — Version info, the update checker, and project links moved from a sidebar section into a compact popup opened from the **About** button next to **Reset All** (also reachable via search: "version", "update").
- **Settings registry architecture** — The monolithic `src/ui/settings.rs` (~2,500 lines) is now `src/ui/settings/`: a declarative registry (`registry.rs`; 47 entries with stable id, section, label, search keywords, featured flag) plus per-section render modules. Adding a setting is one registry entry + one render function; search, chips, essentials, and recently-changed all operate on the registry.
- **Reset All asks first** — Reset All now needs a confirmation, and a reset keeps your recent files and saved session.
- **Settings gear in the ribbon** — With **Use system title bar** on (the custom title bar and its gear are hidden), the ribbon shows a Settings gear. **Esc** closes the Settings tab when no field, shortcut capture, or dialog has focus. See [`settings-esc-open-shortcut.md`](docs/technical/ui/settings-esc-open-shortcut.md).
- **Language list shows every shipped locale** — The Language dropdown lists all ten bundled locales (cs, de, en, es, et, ja, nb_NO, pt, ru, zh_Hans) instead of five. See [`shipped-language-locales.md`](docs/technical/config/shipped-language-locales.md).
- **Terminal settings validation hints** — Startup command, custom prompt patterns (regex), and custom sound path show a red hint when the value looks wrong (bad regex, missing file, unbalanced quotes). The value is still saved. See [`terminal-settings-validation.md`](docs/technical/terminal/terminal-settings-validation.md).

#### Reliability & data safety
- **Settings file survives bad values and corruption** — `config.json` now loads field by field: a wrong-typed value resets only that one setting instead of discarding every setting. A file that is not valid JSON is kept as `config.json.corrupt-YYYYMMDD-HHMMSS` (newest three kept) before defaults load. Saves are atomic (`config.json.tmp`, then rename) and `config.json.bak` is a real copy of the previous file; after a failed load it is not overwritten until you change a setting. A startup toast (visible for 30 s) reports either case. See [`tolerant-settings-load.md`](docs/technical/config/tolerant-settings-load.md), [`corrupt-config-rename.md`](docs/technical/config/corrupt-config-rename.md), [`atomic-config-save.md`](docs/technical/config/atomic-config-save.md), [`config-load-toasts.md`](docs/technical/config/config-load-toasts.md).
- **Settings changes reach disk within about half a second** — A changed setting is written after a 500 ms debounce (or at once when the Settings tab closes) instead of waiting for the next unrelated save or for exit. See [`settings-debounced-save.md`](docs/technical/config/settings-debounced-save.md).
- **Typing undoes in runs, not keystrokes** — Consecutive single characters typed on one line less than 700 ms apart merge into one undo step; a newline, deletion, paste, caret jump, selection change, focus change, or view-mode switch starts a new step. The rule is the same in Raw, Rendered, and Split, and a fenced code block edited in the preview is one undo step per edit session. See [`undo-coalescing.md`](docs/technical/editor/undo-coalescing.md), [`preview-code-block-undo.md`](docs/technical/markdown/preview-code-block-undo.md).
- **Rendered edits are in the document before anything reads it** — Paragraph, list, heading, and table-cell edits write through to the buffer as you type, and pending edits are committed before save, view switch, tab switch, session snapshot, and external-reload checks. The unsaved marker appears on the first keystroke and the Raw pane in Split follows within a frame. See [`rendered-edit-flush.md`](docs/technical/markdown/rendered-edit-flush.md), [`rendered-session-write-through.md`](docs/technical/markdown/rendered-session-write-through.md).
- **Recovery files follow what you did** — Closing a tab deletes its recovery file, so a closed tab cannot reappear on the next start; a clean exit removes recovery files for tabs with no unsaved changes; the "recovered content differs from this file on disk" banner hides once the buffer matches the file again. Session restore brings back the caret only, never a selection. See [`closed-tab-recovery.md`](docs/technical/files/closed-tab-recovery.md), [`clean-exit-recovery-prune.md`](docs/technical/files/clean-exit-recovery-prune.md), [`recovery-conflict-banner.md`](docs/technical/files/recovery-conflict-banner.md), [`session-restore-caret-only.md`](docs/technical/files/session-restore-caret-only.md).
- **Exit and close-window dialogs name the files** — The confirmation lists the modified files and says how many modified untitled notes the Quick note workflow will keep. See [`session-persistence.md`](docs/technical/files/session-persistence.md).

#### Workspace & runtime visibility
- **File tree polish ([#135](https://github.com/OlaProeis/Ferrite/issues/135))** — Hover highlight and active-tab row emphasis in the workspace sidebar. See [`file-tree-panel.md`](docs/technical/ui/file-tree-panel.md).
- **Stats runtime modules (Phase 1)** — Read-only section on the Stats tab: loaded CJK/complex fonts, Mermaid cache size, terminal sessions; LSP row shows **Disabled**. See [`stats-runtime-modules.md`](docs/technical/ui/stats-runtime-modules.md).

#### Code block Run — hardening
- **Shell interpreter dispatch** — Windows `bash`/`shell` without Git Bash fails fast with a clear message; POSIX fences never dispatch to PowerShell on Windows; `sh`/`zsh` fallback chain documented and implemented. See [`code-block-run.md`](docs/technical/markdown/code-block-run.md) § Shell interpreter dispatch.
- **Stable run-state identity** — Inline output keyed by blake3 hash of language + code (survives edits above the fence).
- **Running-with-no-output UX** — "Waiting for output…" placeholder while `RunStatus::Running` with empty streams.
- **Copy / Insert stderr labelling** — Clipboard and fenced insert prefix stderr to match the on-screen panel.

#### Platform & distribution (Tier C)
- **macOS Finder Open With tab routing ([#154](https://github.com/OlaProeis/Ferrite/issues/154))** — Double-click / Open With now opens files in tabs (cold launch via `open_initial_paths`; warm open via update-loop drain). Best-effort winit 0.30 workaround (`application:openURLs:` inject + Carbon `kAEOpenDocuments`); upstream proper delegate API blocked on [winit#1751](https://github.com/rust-windowing/winit/issues/1751) / [winit#3758](https://github.com/rust-windowing/winit/pull/3758). Escape hatch: `open -a Ferrite file.md` or CLI path arg — see [`macos-open-with.md`](docs/technical/platform/macos-open-with.md), [`docs/install/macos.md`](docs/install/macos.md).
- **Optional native title bar ([#115](https://github.com/OlaProeis/Ferrite/issues/115))** — Settings → Appearance: **Use system title bar** on Linux/macOS (default off; restart required). Windows: disabled with tooltip. See [`system-title-bar-setting.md`](docs/technical/platform/system-title-bar-setting.md).
- **Optional Windows Inno Setup installer** — `installer/ferrite.iss` builds unsigned `ferrite-windows-x64-setup.exe`; MSI remains the recommended signed install. See [`inno-setup-installer.md`](docs/technical/platform/inno-setup-installer.md).
- **Allow multiple Ferrite instances** ([#186](https://github.com/OlaProeis/Ferrite/issues/186)) — Settings → Files: **Allow multiple Ferrite windows/instances** (default off). `ferrite --new-instance` always starts a separate process; neither writes the single-instance lock/pid files.
- **Linux WebView build dependencies in CI** ([#156](https://github.com/OlaProeis/Ferrite/pull/156)) — CI and release workflows (and `flake.nix`) install `webkit2gtk`/`wry` prerequisites so the YouTube video-embed WebView builds on Linux. Thanks [@starSumi](https://github.com/starSumi).

### Fixed

- **Non-Windows title-bar drag from maximized restored then snapped back** — Restore + reposition and `StartDrag` in the same frame raced on the fallback path; `StartDrag` now defers one frame after viewport restore so the window stays under the cursor.
- **Emoji font re-read on every font rebuild** — System emoji font bytes are validated once (TTC collections allowed at index 0), cached in a process `OnceLock`, and registered without a no-op `catch_unwind`.
- **Rendered arrow-nav selection leaked across tabs** — Last navigable block memory is scoped per `rendered_editor_id(tab.id)` and cleared on tab close.
- **Rendered caret drift on `&amp;` inside code spans / link text** — `map_displayed_to_raw` skips entity collapsing while inside inline code or link text.
- **Outline heading escape restore desync** — Backslash-escape placeholders encode their index in PUA (`U+E000` + idx) so strip/formatting cannot misalign restore order.
- **Asset filename timestamps with invalid month/day** — Dropped-image filenames use `chrono` UTC formatting instead of approximate day/month math (no month 13).
- **Go-to-line / paste insert disagreed with ropey line breaks** — Line/col → char index now uses ropey's break set (`\r`, U+2028, form-feed, etc.), not `split('\n')` alone.

- **Local image handling leftovers** ([#182](https://github.com/OlaProeis/Ferrite/issues/182)) — Failed preview loads are cached (`Failed { msg, mtime, at }`) and retried only after a 2 s backoff or an mtime change (one `warn` per path). Successful textures include mtime+len in the cache id (metadata at most every 500 ms) so an overwritten `assets/sample.png` refreshes. Table cells show alt text plus an image icon and URL tooltip instead of raw `![](…)` (full inline images remain a v0.3.2 limitation). Drops use `unique_asset_dest_path` and link the file actually written; a drop during rendered click-to-edit flushes the session first. Untitled tabs with no workspace open Save As first; cancelling toasts `image_paste.save_document_first` and writes nothing (never a process-CWD `assets/`). `![x](image.png)` / `./image.png` beside the document resolve for preview. See [`local-image-assets.md`](docs/technical/markdown/local-image-assets.md).
- **Opening several files via Open With spawned several windows** ([#186](https://github.com/OlaProeis/Ferrite/issues/186)) — Single-instance acquisition now takes an OS exclusive lock on `instance.lock` before publishing the TCP port; secondaries wait for an `OK` handshake (missing OK → stale lock, become primary), retry for ~2s if the port is not yet written, and canonicalize forwarded paths against the secondary's CWD (Windows verbatim prefixes stripped).
- **Rendered click-to-edit inside blockquotes corrupted source** — Editing a heading or paragraph in a `>` quote (including `> [!NOTE]` callout bodies) dropped the quote and reset headings to H1, or doubled `> ` on every paragraph commit. Culled (scrolled-out) multi-line blocks also left stale trailing lines. Seed now strips a canonical container prefix; commit re-attaches it and takes heading level / `end_line` from the AST. See [`rendered-edit-container-prefix.md`](docs/technical/markdown/rendered-edit-container-prefix.md).
- **Mermaid parsers panicked on half-typed brackets** — Intermediate Split-view text such as `A}x{ --> B` or `subgraph a] [b` sliced `find`/`rfind` results without checking `start <= end`, aborting the app (`panic = abort`) because `validate_mermaid_source` is not wrapped in `catch_unwind`. Shared `slice_between` now returns `None` for inverted delimiters and parsers fall through to the next shape / plain-id path. Pinned by flowchart unit tests and a mangled-input corpus over `test_md/test_mermaid_*.md` + `test_flowcharts.md`.
- **Arrow-nav into blockquote blocks corrupted the document** — Navigating (ArrowUp/Down) onto a heading or paragraph inside a `>` blockquote seeded the edit session from the *container* node — the quote's concatenated text with the whole quote's line span — so the next commit overwrote the block with merged text. AST resolution is now node-type aware (`BlockRef` → Heading / Paragraph / Table), matching what the render path registers; positional lookup remains only as fallback. Pinned by regression tests (`seed_session_block_text_blockquote_*`, `seed_edit_state_blockquote_heading_resolves_heading_node`).
- **Reload confirm dialog could reload (and wipe) the wrong tab** — `PendingAction::ReloadFromDisk` carried the tab-strip *index*; closing or reordering tabs while the confirmation dialog was open redirected the confirmed reload to whichever tab then occupied that index, silently destroying its unsaved edits. The pending action now carries the unique tab id, revalidated at execution (closed tab → no-op). Also fixed the double-wrapped “Reload failed: Reload failed: …” toast and the contradictory success-after-failure toast (success and failure toasts are now exclusive).
- **Inline Mermaid fit-to-pane consumed the rest of the preview** ([#165](https://github.com/OlaProeis/Ferrite/issues/165)) — `Scene::show` allocates all of `available_size_before_wrap()`, so a fit-mode diagram inside the preview scroll area claimed the remaining document height, pushing all following content below a huge empty block. The Scene now renders inside a child UI bounded to the scaled diagram size.
- **Mermaid measure pass could crash the app** — `measure_mermaid_diagram` ran flowchart parse/layout without the `catch_unwind` guard the render paths have; pathological diagram input panicked the whole app during the fit-to-pane measure that runs before rendering. The measure pass now degrades to scroll mode on panic, matching the render paths.
- **Raw editor edits produced mixed line endings in CRLF files** ([#174](https://github.com/OlaProeis/Ferrite/issues/174) follow-up) — With CRLF now preserved in the buffer, three raw-editor operations were still LF-naive: **Enter** inserted a bare `\n` (mixed EOLs on save), **Backspace** at line start removed only the `\n` of a `\r\n` pair (stray `\r`), and **Delete** at line end removed only the `\r` (appeared to do nothing). Enter now inserts the tab's line ending; both deletions join the full CRLF pair. Pinned by editor unit tests.
- **Video drag-resize converted CRLF files to LF** ([#174](https://github.com/OlaProeis/Ferrite/issues/174) follow-up) — `rewrite_video_embed_dimensions` rebuilt the buffer with `lines()` + `join("\n")`; it now rejoins with the document's detected line ending (`LineEnding::split_lines` / `join_lines`).
- **Insert TOC mixed line endings into CRLF files** ([#174](https://github.com/OlaProeis/Ferrite/issues/174) follow-up) — TOC generation joined entries and markers with `\n`; the block and its surrounding padding now use the document's detected line ending.
- **UTF-16 CRLF files misdetected as LF on open** ([#174](https://github.com/OlaProeis/Ferrite/issues/174) follow-up) — File open, session restore, and background load ran `LineEnding::detect_from_bytes` on pre-decode bytes, so UTF-16LE CRLF (`0D 00 0A 00`) was counted as bare LF; Enter and line ops then inserted `\n` and save produced mixed EOLs. All three paths now call `detect_from_content` after decoding (matching the reload path). See [`line-ending-preservation.md`](docs/technical/files/line-ending-preservation.md).
- **Clipboard image paste fired from the wrong contexts** ([#164](https://github.com/OlaProeis/Ferrite/issues/164) follow-up) — Ctrl/Cmd+V with image bytes on the clipboard saved a PNG + inserted markdown even while typing in the Find bar, a settings field, or an active rendered-block TextEdit; it also triggered on **Ctrl+Shift+V** and repeated on key auto-repeat (one asset file per repeat). Paste now requires the raw editor to own keyboard focus (or no focused widget, e.g. rendered preview), excludes Shift, and ignores auto-repeat. Same-second pastes no longer silently overwrite the previous PNG — asset writes de-duplicate filenames (`-1`, `-2`, …) and the markdown links the file actually written. Context-menu paste now resolves `assets/` against the workspace root for unsaved documents instead of the process CWD.
- **Split view: preview overwrote the raw editor's scroll metrics** — The rendered preview pane persisted its `scroll_offset` / `content_height` / `viewport_height` into the tab every frame, clobbering the raw pane's values (raw scroll restore landed at the preview offset; raw Find scroll math used preview heights). Preview metrics now live in dedicated `preview_content_height` / `preview_viewport_height` fields consumed by Find-in-preview (#175); the shared fields belong to the raw editor in split mode.
- **Arrow Up/Down does not navigate in Rendered view** ([#170](https://github.com/OlaProeis/Ferrite/issues/170)) — ArrowUp/ArrowDown move between navigable preview blocks (headings, paragraphs, list items). Inside click-to-edit, arrows move the caret on visual rows and leave to the adjacent block at the first/last row. With preview lock on there is no block cursor, so Up/Down scroll the preview by a fixed step instead (edits remain gated). Raw and Split raw-pane arrows are unchanged. See [`rendered-arrow-navigation.md`](docs/technical/markdown/rendered-arrow-navigation.md).
- **Find does not scroll to matches in Rendered / Split** ([#175](https://github.com/OlaProeis/Ferrite/issues/175)) — Enter / F3 (and find next/prev) now scroll the Rendered and Split preview viewports to the current match, using line-mapping Y when available and falling back to source-line scroll. Ctrl+F focuses the query and **selects all** existing text so typing replaces it. Raw find scroll unchanged. See [`find-in-rendered.md`](docs/technical/editor/find-in-rendered.md).
- **Search-in-Files CJK crash and caret drift** ([#178](https://github.com/OlaProeis/Ferrite/issues/178)) — Multi-byte queries no longer panic (byte `+1` advance removed); literal search runs on the original line via escaped regex; `char_offset`/`match_len` are character counts with CRLF-aware line advancement; whole-word find rejection uses UTF-8-safe advance. See [`search-in-files-offsets.md`](docs/technical/editor/search-in-files-offsets.md).
- **CRLF line endings normalized on preview edit / save** ([#174](https://github.com/OlaProeis/Ferrite/issues/174)) — Opening a Windows CRLF `.md` and editing in Rendered/Split (or running line ops / formatting) no longer rewrites the whole buffer to Unix LF. Each tab stores a dominant `LineEnding`; buffer rebuild helpers rejoin with `split_lines` / `join_lines`; save writes encoded content bytes without forcing LF. Mixed-EOL files still pick one majority (or first) ending — perfect per-line mixed rewrite is out of scope. See [`line-ending-preservation.md`](docs/technical/files/line-ending-preservation.md).
- **HTML entities shown as glyphs in Rendered/Split** ([#173](https://github.com/OlaProeis/Ferrite/issues/173)) — Named/numeric entities (`&amp;`, `&rarr;`, `&reg;`, `&#…;`, `&#x…;`) render as Unicode characters instead of raw entity text or `«HTML»`. Entity-only `HtmlInline` nodes decode at parse time (`html_entities.rs`); unrecognized HTML tags remain passthrough. Unknown named entities stay literal (`&foo;`). See [`html-entities.md`](docs/technical/markdown/html-entities.md); fixture: [`test_md/test_html_entities.md`](test_md/test_html_entities.md).
- **Document Stats panic on multi-byte line starts** ([#171](https://github.com/OlaProeis/Ferrite/issues/171)) — Typing `§`, `ß`, `é`, or CJK at the start of a line crashed Ferrite because `DocumentStats::is_list_item` used byte-length gates and `.unwrap()` on character indices. List detection is now character-aware (`chars().next()` / `matches!`); ASCII markers (`- `, `* `, `1. `) unchanged. See [`document-stats-list-detection.md`](docs/technical/editor/document-stats-list-detection.md).
- **Local drag-drop images not rendering in preview** ([#164](https://github.com/OlaProeis/Ferrite/issues/164)) — Dropped images still saved under `assets/` and inserted as `![](assets/…)`, but Rendered/Split could show “Image not found” for MarkText-style paths (`./assets/…`, backslashes, bare filenames). Preview now resolves via `resolve_local_image_path` (document dir → workspace → bare name under `assets/`); shared `assets_dir_for_paths` with drop/paste; remote `https://` unchanged. See [`local-image-assets.md`](docs/technical/markdown/local-image-assets.md).
- **YouTube inline embed Error 153 and WebView focus steal** ([#119](https://github.com/OlaProeis/Ferrite/issues/119)) — Trusted YouTube embeds no longer navigate the child WebView directly to `youtube.com/embed/…` (YouTube returns **Error 153: Video player configuration error** for top-level embed URLs). Playback now uses a wry custom-protocol relay page with an iframe, `referrerpolicy="strict-origin-when-cross-origin"`, and `origin=location.origin`. Child WebViews are created with `with_focused(false)`; `focus_parent()` runs on teardown and each frame when the pointer is outside the embed (or over the split raw pane / title bar) so WebView2 does not keep HWND focus and lock window drag or raw editing while a video plays. Native WebViews are hidden (`set_visible(false)`) only where a foreground egui overlay rect intersects the embed (unsaved-changes dialog, quick switcher, command palette, find/replace, etc.) so modals paint above the player without removing video in non-overlapping regions. Fixed the occlusion pass never firing: `end_frame()` cleared the per-frame embed-rect map before `apply_foreground_occlusion()` ran (overlays render after the markdown pass), so every intersection test saw an empty map and the WebView was unconditionally re-shown each frame — embed rects now persist until the next `begin_frame()`. The embed WebView is also hardened with a navigation allowlist (relay page + `youtube-nocookie.com` player only; everything else blocked and logged) and a new-window handler that denies popups and routes "Watch on YouTube"-style links to the system browser. **Multi-window:** opening a second document window no longer destroys the primary window's video WebView every frame (the player vanished while a second window was open) — secondary viewport passes shared `render_central_panel()` and tore down the WebViews via `end_frame`/`clear_all()`; inline WebView playback is now primary-window-only (`ViewportId::ROOT` gate), secondary windows render embeds via the thumbnail → system-browser fallback, and occluder rects from secondary viewports are ignored. Failed WebView creates are blacklisted per embed key to avoid per-frame recreate stalls. See [`video-embeds.md`](docs/technical/markdown/video-embeds.md) § Multi-window. See [`video-embeds.md`](docs/technical/markdown/video-embeds.md) § Relay page / Focus handling / Modal z-order.
- **GitHub HTML subset — parser & rendered view** — Post-ship fixes for Phases 1–2 (manual fixture: [`test_md/test_github_html.md`](test_md/test_github_html.md)). **Parser:** `coalesce_inline_wrapper` no longer indexes a stale close tag after `drain()` (crash on `<kbd>` chords such as `Ctrl+Shift+P`). **Parsing:** single-line `<div align="…">…</div>` blocks coalesce into `AlignedDiv` instead of `«HTML»` passthrough. **Rendering:** paragraphs with `<kbd>`, `<sup>`, `<sub>`, or inline `<br>` use AST inline rendering (not raw source text); rich `<summary>` HTML (e.g. `<strong>`) renders as formatted inline text; center alignment positions shrink-wrapped blocks via layout justify (avoids galley `halign` bleeding into the split-view divider). See [`github-html-subset.md`](docs/technical/markdown/github-html-subset.md), [`github-html-block-subset.md`](docs/technical/markdown/github-html-block-subset.md).
- **Windows single-instance foreground** ([#147](https://github.com/OlaProeis/Ferrite/issues/147)) — Opening a file from Explorer into an already-running Ferrite window now raises the existing window more reliably. The secondary process reads `instance.pid` and calls `AllowSetForegroundWindow(primary_pid)` before forwarding paths; the primary also sends `ViewportCommand::RequestUserAttention(Informational)` when focus alone is insufficient. Thanks [@starSumi](https://github.com/starSumi) ([PR #148](https://github.com/OlaProeis/Ferrite/pull/148)). See [`single-instance.md`](docs/technical/platform/single-instance.md).
- **Test build baseline** ([#152](https://github.com/OlaProeis/Ferrite/pull/152)) — `#[cfg(test)]` imports for history undo tests, code-execution status glyphs, and flowchart parser helpers; back-edge layout test uses shared `expand_rect`. Thanks [@starSumi](https://github.com/starSumi).
- **Exit / close "Don't Save" resurrected discarded changes on restart** — Shutdown ordering bug: answering **Don't Save** in the exit dialog could still leave recovery JSON and `has_unsaved_content: true` in `session.json` because `on_exit()` ran afterwards and unconditionally re-persisted every still-modified tab. On the next launch the identity gate passed (same path, unchanged disk) and the **Recovered content differs from this file on disk** banner — plus the autosave restore dialog when reopening the file — offered changes the user had explicitly thrown away. **Fix:** `discard_unsaved_on_exit` defers cleanup to `on_exit`, which skips only the prompted tab set via `save_recovery_content_excluding()`, deletes their `recovery/<id>.json` and autosave temps, and forces `has_unsaved_content: false` in the captured session. Quick-note scratch buffers (non-prompting pathless tabs) keep their recovery content. Crash-recovery path unchanged. See [`session-persistence.md`](docs/technical/files/session-persistence.md) § On Exit with "Don't Save".
- **Exit / window-close "Save" only saved the active tab** — With two or more modified tabs the exit confirmation could never complete (**Save** re-saved the same tab forever). `handle_save_all_modified_tabs()` now saves every tab that triggered the prompt; pathless tabs are activated and routed through Save As one at a time; a failed or cancelled save keeps the dialog open.
- **Window-close "Save" did nothing** — `PendingAction::CloseWindow` had no Save branch; it now saves that window's modified tabs and closes when clean.
- **Tab / window "Don't Save" left autosave backups behind** — Discarded changes could reappear via the auto-save restore dialog on reopen; autosave temp files are now deleted alongside recovery files when the user confirms discard (tab close, window close, and exit).
- **Multi-window unsaved-dialog cleanup targeted wrong tabs** — Close-tab confirmation collected the tab id via the global store index instead of the window strip index; window-close confirmations did not clean per-tab recovery or UI state. Both fixed.
- **Windows 11 custom title bar: double-click restore disabled move/resize** ([#153](https://github.com/OlaProeis/Ferrite/issues/153)) — Restoring from maximized via title-bar double-click could leave the window stuck (no drag, no edge resize) until restart; the restore button and Win+↓ were unaffected. `StartDrag` no longer fires on double-click frames. Reported on Windows 11; not reproduced on Windows 10. See [`custom-title-bar.md`](docs/technical/platform/custom-title-bar.md).
- **Custom title bar: drag-to-unmaximize restored** — Refines the [#153](https://github.com/OlaProeis/Ferrite/issues/153) fix. Rather than fully suppressing `StartDrag` while maximized, dragging the title bar of a maximized window now restores it first (`ViewportCommand::Maximized(false)`) and then begins the move, matching standard OS behaviour while still avoiding the stuck-drag race. Unit-tested in `src/app/title_bar.rs`.
- **Custom title bar clipped when maximized borderless (Windows)** — A maximized borderless window can sit a few px above the monitor (the invisible resize-frame overhang), clipping the title bar and its controls. `maximized_top_overhang()` adds compensating top padding only for small negative offsets; large negatives (monitors with a negative-origin layout, e.g. a display above the primary) are ignored. Unit-tested in `src/app/title_bar.rs`.
- **Mermaid flowchart subgraph title width unstable** ([#159](https://github.com/OlaProeis/Ferrite/pull/159)) — Subgraph container width no longer oscillates frame-to-frame when the title is the widest element; title measurement is clamped into the layout width in `src/markdown/mermaid/flowchart/layout/mod.rs`.
- **Mermaid `subgraph` multi-word and CJK bare titles** ([#165](https://github.com/OlaProeis/Ferrite/issues/165)) — Full title text is preserved instead of truncating at the first space.
- **Dense flowchart layout (30+ edges)** ([#165](https://github.com/OlaProeis/Ferrite/issues/165)) — Wider fan-out spacing and extra crossing-reduction passes; legible on FC-165a without node overlap.
- **Outline panel CommonMark unescape** ([#166](https://github.com/OlaProeis/Ferrite/issues/166)) — Backslash escape sequences in heading titles now match preview rendering.
- **Windows git status: verbatim paths and untracked detection** — File-tree git badges could miss or misreport files under Windows verbatim (`\\?\`) repository paths and certain untracked states; `src/vcs/git.rs` now normalizes verbatim paths and detects untracked files defensively (with a follow-up correctness fix). Thanks [@starSumi](https://github.com/starSumi) ([PR #160](https://github.com/OlaProeis/Ferrite/pull/160), [PR #161](https://github.com/OlaProeis/Ferrite/pull/161)).
- **Video embed drag-resize snapped back on release** — The bottom-right resize handle computed size as `drag_start + drag_delta` each frame (per-frame delta only), so the embed never grew during the drag and reverted to its original size when released. Drag now accumulates per-frame deltas into the running pending size (`accumulate_resize`, clamped to minimums) in `src/markdown/video_render.rs`. Regression-tested.
- **Split-view undo corrupted rendered-edit commits** ([#167](https://github.com/OlaProeis/Ferrite/issues/167)) — Undo after mixing direct raw-pane edits with rendered-block commits in Split view could restore the wrong intermediate state. Rendered commits now enqueue dedicated undo entries applied via `Tab::apply_rendered_commit_undo_entries`; interleaved direct edits keep their own steps. Regression-tested (including the end-to-end #167 repro). Fixture: [`test_md/test_copy_and_split_undo.md`](test_md/test_copy_and_split_undo.md).
- **Extra spaces when copying from Rendered view** ([#162](https://github.com/OlaProeis/Ferrite/issues/162)) — Selecting and copying text in the rendered preview inserted stray spaces between inline spans (`item_spacing.x` leaked into galley layout). Inline layout now uses zero horizontal item spacing. Fixture: [`test_md/test_copy_and_split_undo.md`](test_md/test_copy_and_split_undo.md).
- **Settings search-first widgets lost drag/focus on first change** — Changing a setting on the overview moved it into Recently Changed next frame, shifting egui auto-ids so sliders dropped, the color picker closed, and text fields lost focus. Each entry now has a stable `id_salt`; overview recents stay frozen for the visit; shortcut rebinds are excluded from recents; persisted recents are sanitized to known ids and `MAX_RECENTLY_CHANGED` (8). Ctrl+F no longer consumes while capturing a shortcut or when another widget (e.g. the integrated terminal) has focus.

#### Pre-release review fixes (2026-08-08 audit)
- **Reload from Disk corrupted non-UTF-8 files** — `apply_external_disk_reload` force-decoded as UTF-8 and stamped the tab `utf-8`, so reloading a UTF-16 / Windows-1252 file produced mojibake that the next save wrote over the original. Reload now decodes with BOM detection + chardetng (same policy as file open), records the real encoding, and detects line endings from decoded content (UTF-16 CRLF no longer misdetected as LF). Applies to both Ctrl+Shift+R and the workspace watcher.
- **Reload from Disk silently discarded pending rendered edits** — The rendered-edit session flushed *after* the modified check, so un-committed WYSIWYG edits made the tab look clean and were lost with no confirmation. Flush now runs first; image/PDF viewer tabs no longer reload.
- **Smart-paste URL-over-selection crashed near multi-byte text** — Selecting a word beside CJK/emoji and pasting a URL searched a ±20-byte window and sliced it without char-boundary alignment, aborting the app. Link creation now uses the FerriteEditor selection’s char-index range → `char_index_to_byte_index` → direct replace (`replace_selection_with_link`). `consume_smart_paste` and auto-close pre-render no longer clone the full document every frame — only when paste or bracket input is present (`events_indicate_paste` / `events_indicate_auto_close`). See [`smart-paste.md`](docs/technical/markdown/smart-paste.md).
- **Clipboard image paste crashed on multi-byte text** ([#164](https://github.com/OlaProeis/Ferrite/issues/164)) — Cursor char column was used as a byte offset when inserting `![](assets/…)`; CJK/emoji/accented text before the caret panicked mid-codepoint. Same fix applied to the smart-paste image-insert path (`cursor_byte_from_line_col`).
- **Duplicate/Move/Delete Line crashed or misplaced the cursor on multi-byte lines** — Cursor restore math mixed char columns with byte offsets; now computed entirely in characters.
- **Rendered Arrow-nav could truncate blocks** ([#170](https://github.com/OlaProeis/Ferrite/issues/170)) — Navigating to an off-screen multi-line paragraph seeded the edit session with only its first line (and headings via raw-line hash-stripping); one keystroke then committed the truncated text over the full block. Seeding now resolves the parsed AST node, matching the render/commit paths. Also fixed line-1 blocks resolving to the document root node (whole-file span) in the flush path.
- **Multi-cursor Tab indent could corrupt text** ([#177](https://github.com/OlaProeis/Ferrite/issues/177)) — Mixing a multi-line selection with a Ctrl+click caret/range and pressing Tab could insert the indent into the wrong line (stale offsets after selection delete). Char ranges are now snapshotted before mutation, and carets on block-indented lines shift with the indent.
- **Mermaid flowcharts never used real font metrics** ([#165](https://github.com/OlaProeis/Ferrite/issues/165)) — The fit-to-pane measure pass cached byte-length-estimated layouts under the renderer's cache key, so CJK labels laid out ~65% too wide everywhere. Estimated entries are now flagged and the renderer replaces them with real-font layouts.
- **Mermaid inline fit-to-pane polish** ([#165](https://github.com/OlaProeis/Ferrite/issues/165) follow-up) — Fit diagrams clip to the preview (no status-bar bleed) and no longer jitter under the scroll wheel; parallel `&` edge lanes stay grouped per node pair and clamped inside the node box; sequence autonumber badges sit at the arrow start and use saturating counters; measure uses real font metrics once per frame; popup layout width matches the inline pane.

#### Linux QA close-out (autonomous GrokBot runs, 2026-10 → 2026-11)

Four QA rounds on Debian 13 / X11 logged `ISS-1` … `ISS-79`. Fixes landed in `5325e9b`, `97347d3`, `51f5a3a`, `5eec844`, `221b6ae`, `8c9c2d5`, and `e56243c`; reports, re-run gates, and the fix-commit map are in [`grokbot/README.md`](grokbot/README.md). Many rows fix features that are new in this release.

*Crashes and hangs*
- **Rendered arrow navigation could freeze the app** (ISS-1) — The arrow-navigation selection key was computed while egui's memory lock was held; the lock is not re-entrant, so release builds deadlocked and debug builds panicked.
- **Linux: the first YouTube embed aborted the app** (ISS-2) — wry's child WebView needs an initialised GDK X11 display, and winit never initialises GTK. Ferrite now initialises GTK on the first embed, checks the display really is X11, pumps the GTK loop while WebViews exist, and falls back to the thumbnail on any failure.

*Document integrity*
- **Switching a clean document to Rendered marked it modified and could rewrite headings** (ISS-68) — Headings were seeded into the edit session as already edited, and the per-frame write-through rewrote them through a plain-text conversion that strips backticks and inline HTML. Blocks are now seeded clean and only the block being edited is written. See [`rendered-session-scope-and-seed.md`](docs/technical/markdown/rendered-session-scope-and-seed.md).
- **Editing a code block in the preview could write a duplicate heading into a blank line, drop typed characters, and undo one keystroke at a time** (ISS-40, ISS-65) — A heading commit into a line that is no longer a heading is skipped; the code-block editor keeps one identity and its focus for the whole edit; the edit is one undo step. See [`preview-code-block-textedit-identity.md`](docs/technical/markdown/preview-code-block-textedit-identity.md).
- **Save could miss an edit still focused in a rendered table cell** (ISS-41) — See *Reliability & data safety* under Added.
- **Typing a backtick fence one character at a time exploded into repeated closers** (ISS-7) — Auto-close no longer re-fires on its own insert, typing a closer that is already there skips over it, and backtick/quote runs do not auto-close. See [`auto-close-brackets.md`](docs/technical/editor/auto-close-brackets.md).
- **Tab with a single-line selection replaced the selected text** (ISS-67) — Any non-empty selection now indents its lines. See [`indent-selection.md`](docs/technical/editor/indent-selection.md).
- **UTF-16 files with a BOM were treated as binary** (ISS-3) — The BOM is honoured before the null-byte check, and a decoded sample decides whether the file is text.
- **`--new-instance` could overwrite the primary instance's session and settings** (SI-3) — A second process no longer treats a live primary's `session.lock` as stale, and keeps its session and config writes separate. See [`session-persistence.md`](docs/technical/files/session-persistence.md).
- **Closing a secondary window from the window manager did nothing** (SES-3) — Alt+F4 or the native close button on a second window that needed no save prompt was dropped. Fixed; see *Changed* for the new prompt rule. See [`multi-window-implementation.md`](docs/technical/platform/multi-window-implementation.md).
- **Session-restore typing hardening** (ISS-36) — One QA run saw a restored tab's buffer replaced by three typed characters; it could not be reproduced. Session restore no longer restores a selection, the editor instance cannot be observed half-swapped within a frame, and a one-frame shrink of more than half the buffer is logged and recorded as its own undo step so a single Ctrl+Z restores the text. See [`iss-36-session-restore-typing-investigation.md`](docs/technical/files/iss-36-session-restore-typing-investigation.md).

*Rendered view*
- **Arrow navigation got stuck inside nested blocks** (ISS-64) — Block widget ids depended on UI nesting depth, so the focus hand-off targeted a different id than the block's editor inside blockquotes and horizontal layouts. Ids now resolve against one stored scope.
- **Click-to-edit caret landed about ten characters off on lines with mixed formatting** (ISS-52) — The display-to-source mapping now accounts for hidden bold, italic, code, and link delimiters. See [`inline-display-to-raw.md`](docs/technical/markdown/inline-display-to-raw.md).
- **Copying a mouse selection from a highlighted code block inserted spaces at token boundaries** (ISS-39) — The copy is now byte-identical to the source. See [`code-block-selection-copy.md`](docs/technical/markdown/code-block-selection-copy.md).
- **Two adjacent single-line `<div align>` blocks rendered the document's first line** (ISS-33) — Each block renders its own content.
- **Bold and italic inside link text showed as raw markers in table cells** (ISS-35).
- **Mermaid: clicks and hover on a fit-to-pane diagram did not reach the popup button** (ISS-8); **CJK node boxes were 1.6–1.7× wider than their labels** (ISS-59) — Labels are measured with the font they are painted with. See [`cjk-label-measure-paint-parity.md`](docs/technical/mermaid/cjk-label-measure-paint-parity.md).
- **Split-view scroll sync ignored scrolling right after a sync move and lost its place past the first screen** — The fixed 80 ms suppression window is replaced by per-pane echo flags, the follower is re-targeted every frame the master moves, and rendered line mappings are sorted before lookup.

*Editor, search, and spellcheck*
- **Opening a Search-in-Files result put the caret at the start of the line** (ISS-4) — The caret now lands on the match column.
- **Alt-only shortcuts such as Alt+Z also typed their letter** (ISS-62).
- **Shift+Tab did not outdent a line indented with a hard tab** (ISS-51).
- **Spellcheck** — Tokenizer corrections (ISS-47); squiggles sit under the right word on wrapped lines (ISS-48, [`diagnostic-squiggle-wrap.md`](docs/technical/editor/diagnostic-squiggle-wrap.md)); the unknown-word tooltip no longer paints over an open context menu (SPL-3, ISS-75, [`diagnostic-hover-popup-guard.md`](docs/technical/editor/diagnostic-hover-popup-guard.md)).
- **Raw table column guides followed the header row only** (ISS-61) — Guides are computed per row; they stay off while word wrap is on. See [`raw-table-column-guides.md`](docs/technical/editor/raw-table-column-guides.md).
- **Middle-click did not close a tab when the drag handler claimed the click** (ISS-45).
- **Status bar line count went stale after line operations, and the Vim indicator stayed after Vim mode was turned off** (ISS-25). See [`status-bar.md`](docs/technical/ui/status-bar.md).
- **Ctrl+V with an image-only clipboard did nothing** (ISS-5) — egui swallows the key press after failing to read clipboard text, so paste intent is now also detected from the key release; a toast reports a clipboard image that cannot be read (ISS-46).
- **Python code blocks lost output printed before Stop or timeout** (ISS-55) — Runs set `PYTHONUNBUFFERED=1`.

*Settings, terminal, and workspace*
- **Settings search and persistence** — The first keystrokes after opening Settings were dropped (ISS-18); the Keyboard chip counted 1 while searching instead of the matching shortcut rows (ISS-15); the All view could not scroll to its end (ISS-14); emoji typed into the search field showed as missing glyphs (ISS-29); a changed toggle was not written until exit while the window kept repainting (ISS-74).
- **`max_recent_files = 0` was reset to the default** (ISS-11) — Zero now means "do not remember recent files".
- **Syntax themes `ansi` and `base16*` rendered unreadable text** (ISS-10) — Their palette-encoded colours resolve to readable colours for the current light/dark mode.
- **The terminal panel loaded a saved layout on first open with Auto-load Layout off** (ISS-43).
- **The workspace file watcher reloaded files Ferrite had just saved** (GIT-3) — Own saves are recognised by path, modification time, and length. See [`file-watcher-own-save.md`](docs/technical/files/file-watcher-own-save.md).
- **A forwarded file open raised the last-focused window instead of the window that owns the tab** (ISS-34). See [`forwarded-open-owning-viewport.md`](docs/technical/platform/forwarded-open-owning-viewport.md).
- **Linux custom title bar: double-click restore and drag from maximized** (ISS-54). See [`linux-custom-title-bar-iss-54.md`](docs/technical/platform/linux-custom-title-bar-iss-54.md).
- **Large CSV files showed the "Showing raw content" banner together with the grid** (CSV-4).
- **The window did not repaint after debounced Find results or Settings edits until the pointer moved** (ISS-24). See [`repaint-after-deferred-ui-updates.md`](docs/technical/ui/repaint-after-deferred-ui-updates.md).
- **Emoji followed by a variation selector (U+FE0F) showed a missing-glyph box** (ISS-30) — Fixed with a patched `vendor/epaint`; emoji remain monochrome (see *Deferred*).
- **`recovery.session.tabs_unsaved` had no translation key** (ISS-20) — Added for en, de, es, ja, zh_Hans.

#### Editor and file safety (late 0.3.1)

- **A CSV cell commit could erase a same-length Raw edit** ([#196](https://github.com/OlaProeis/Ferrite/issues/196)) — The editable table cache hashed only a sample of longer files, so an edit in the middle that did not change the file length looked unchanged. The next cell commit wrote the stale rows back over the document. That cache now uses a full-content hash. Files at or above the large-file threshold stay read-only. See [`csv-viewer.md`](docs/technical/viewers/csv-viewer.md).
- **Arrow keys in a rendered CSV left the table** — After a few presses the highlight stopped and the caret jumped into a neighboring field, such as the Tasks description. The table now keeps arrow keys and Tab, and the highlight clamps at the edges of the grid. Cells are click targets only, not separate focus stops. See [`csv-viewer.md`](docs/technical/viewers/csv-viewer.md).
- **Switching encoding on a dirty tab discarded unsaved edits** ([#197](https://github.com/OlaProeis/Ferrite/issues/197)) — The status-bar encoding picker re-decoded the last saved bytes and cleared the modified flag with no prompt. A dirty tab now asks first: **Save** (write with the current encoding, then switch), **Don't Save** (reload the last saved bytes), or **Cancel**. A clean tab still switches immediately. See [`encoding-switch-confirm.md`](docs/technical/files/encoding-switch-confirm.md).
- **A legacy-encoding save could replace characters with `&#NNNN;`** ([#198](https://github.com/OlaProeis/Ferrite/issues/198)) — Characters the chosen encoding cannot store were written as HTML numeric references and the save reported success. That save is now refused. The dialog offers **Save as UTF-8** or **Cancel**; nothing is written until UTF-8 is chosen. UTF-8 and UTF-16 saves are unchanged. See [`lossy-encoding-save.md`](docs/technical/files/lossy-encoding-save.md).
- **Rendered list items dropped everything after the first paragraph, and editing a wrapped item deleted the continuation** — Paragraphs, headings, code blocks, quotes, and tables nested in a list item now render under the marker and stay inside the item when edited. A hard-wrapped item (hanging indent) keeps every line of its paragraph; committing no longer replaces the whole span with the first line. Enter still leaves the item.
- **Shift+Enter in a rendered paragraph could delete the blocks below it** — After a soft break, the live write-through still used the old end line, so the next keystroke overwrote the following paragraph. An open block now replaces only the lines it last wrote. See [`rendered-edit-source-range.md`](docs/technical/markdown/rendered-edit-source-range.md), [`rendered-edit-session-paragraphs-lists.md`](docs/technical/markdown/rendered-edit-session-paragraphs-lists.md).

### Changed

- **Default shortcuts** — **Close Workspace** is now **Shift+F12**; it shared **F12** with Open Workspace ([#200](https://github.com/OlaProeis/Ferrite/issues/200)). **Numbered List** is now **Ctrl+Shift+7**, because **Ctrl+Shift+N** opens a New Window. A test asserts that every default binding is unique. Shortcuts you rebound yourself are kept.
- **Closing a window prompts for a modified untitled note** — Window close uses the tab-close rule rather than the app-exit rule: the window's tabs are gone once it closes, so session recovery cannot keep a Quick note the way it does at app exit. App exit is unchanged. See [`quick-note-workflow.md`](docs/technical/config/quick-note-workflow.md).
- **Build and packaging** — Linux builds now need the WebKitGTK 4.1 and libsoup 3 development packages (`libwebkit2gtk-4.1-dev`, `libsoup-3.0-dev` on Debian/Ubuntu) for the `wry` 0.55 video-embed WebView, plus `gtk` / `gdkx11` 0.18; Windows playback uses the WebView2 runtime and falls back to the thumbnail when it is missing. The new default Cargo feature `spellcheck` pulls in `spellbook` 0.4.2 and bundles the en_US Hunspell dictionary under `assets/dictionaries/` (license included). `epaint` is patched from `vendor/epaint` through `[patch.crates-io]`. `arboard` enables `wayland-data-control`.

- **Settings panel layout** — Sidebar section tabs replaced by the search bar + filter chip header (see *Settings redesign* under Added). The Keyboard section's separate filter box is gone — the main search filters shortcut rows directly; "change shortcut" deep-links (e.g. from the markdown cheat sheet) now prefill the main search instead. New locale keys under `settings.*` (`search_hint`, `filter_all`, `recently_changed`, `essentials`, …) added for en, de, es, ja, zh_Hans, nb_NO, et; other locales fall back to English.
- **Mermaid `subgraph id Title` header parsing** ([#165](https://github.com/OlaProeis/Ferrite/issues/165)) — To match mermaid.js, a bare multi-word subgraph header (`subgraph myId Some Title`) is now treated as a full display title with an auto-generated id, instead of first-token id + remainder title. Documents whose edges referenced the old first-token id should switch to the explicit `subgraph id[Title]` form. See [`flowchart-subgraph-header-parsing.md`](docs/technical/mermaid/flowchart-subgraph-header-parsing.md).

### Deferred

- **Multi-window panic `working window must exist`** ([#214](https://github.com/OlaProeis/Ferrite/issues/214)) → **v0.3.2**. v0.3.1 aborts in `track_tab_activation` when the working-window id points at a window that is already gone (New Window, a focus change, or a closed secondary window). Reported on Xubuntu by [@animaone](https://github.com/animaone).
- **LSP integration (entire epic)** → **v0.3.2+** — All phases (transport hardening, problems panel, hover, go-to-def, completion, `lsp` feature-flag removal) deferred from v0.3.1 to prioritize Mermaid wave 2 and multi-window. Code remains in-tree behind the `lsp` Cargo feature flag; Stats panel shows LSP as **Disabled**. Planning docs unchanged; [`lsp-problems-panel.md`](docs/technical/lsp/lsp-inline-diagnostics.md) not added.
- **Word wrap toolbar/ribbon icon ([#145](https://github.com/OlaProeis/Ferrite/issues/145))** — Tier C; Alt+Z and command palette ship instead.
- **Stats panel Phase 2** (manual font unload, clear Mermaid cache) — Tier C → v0.3.2.
- **Mermaid drag-to-reposition** with `%% @pos` write-back — Tier C → v0.3.2 (`@pos` parse + layout ship).
- **Dense flowchart layout parity (30+ edges)** ([#165](https://github.com/OlaProeis/Ferrite/issues/165)) → **v0.3.2** — v0.3.1 improves spacing and crossing reduction but still differs from mermaid.live on very dense diagrams: higher crossing count, parallel `&` edge lanes stack differently, no edge bundling or orthogonal splines. See [`dense-flowchart-layout.md`](docs/technical/mermaid/dense-flowchart-layout.md), [`mermaid-parity-matrix.md`](docs/technical/mermaid/mermaid-parity-matrix.md).
- **File tree context menu: Open with system default ([#142](https://github.com/OlaProeis/Ferrite/issues/142))** — Tier C → v0.3.2 (automatic fallback ships).
- **GitHub HTML Phase 3** (nested HTML, HTML tables) — v0.3.2 per PRD.
- **Platform gates [#106](https://github.com/OlaProeis/Ferrite/issues/106) / [#111](https://github.com/OlaProeis/Ferrite/issues/111)** — KBD-8/KBD-9 matrix rows still open; community verification welcome.
- **Linux: inline YouTube playback shows Error 153** (QA ISS-69) → **v0.3.2**. On WebKitGTK the relay page keeps the `ferrite-video://` origin, so YouTube receives no HTTP referrer or origin and refuses the embed; offline, the WebView leaves a black rectangle. Windows is not affected (WebView2 maps the custom protocol to an `https://` origin). Use the thumbnail, which opens the video in the browser. The fix is specified as task 1 of [`prd-v0.3.1-qa-round3-closeout.md`](docs/ai-workflow/prds/prd-v0.3.1-qa-round3-closeout.md) and is not in this release.
- **Mermaid subgraph layout** (QA ISS-32) → **v0.3.2** — Edges through subgraph title bands, nested subgraphs laid out flat, subgraph-to-subgraph edges creating phantom nodes, per-subgraph `direction` ignored. See [`grokbot-round2-fidelity-decisions.md`](docs/technical/mermaid/grokbot-round2-fidelity-decisions.md).
- **Tab / Shift+Tab on a Rendered list item** (QA ISS-71) → **v0.3.2** — Never implemented; indent and outdent work in the Raw editor.
- **Copy from a formatted paragraph in Rendered gives Markdown source** (QA ISS-70) → **v0.3.2** — Click-to-edit switches the paragraph to its source, so Ctrl+C copies Markdown. A "copy as plain text" path is planned.
- **Single-line `<div align>` is left-aligned** (QA T3-44) → **v0.3.2** — Content renders; `align` is applied only to the multi-line form.
- **ja / zh_Hans: some Keyboard group headers and command names are still English** (QA EXTRA-SET-7) → **v0.3.2**.
- **Colour emoji** (QA ISS-30) — egui/epaint draws outline glyphs only, so emoji are monochrome and some sequences (flags, ZWJ) degrade. Documented limitation; see [`emoji-rendering-limitation.md`](docs/technical/platform/emoji-rendering-limitation.md).
- **By design, recorded during QA** — Raw **Enter** does not continue list markers (ISS-49); files with mixed line endings keep each line's ending on save (ISS-50).

## [0.3.0] - 2026-05-22

Platform refresh: export, code run, Mermaid first wave, **rendered edit session** (WYSIWYG block switching), accent, quick-note workflow, Phosphor icons — on **eframe / egui 0.34.2** with **Rust 1.92** MSRV. See [`docs/technical/platform/eframe-egui-034-upgrade.md`](docs/technical/platform/eframe-egui-034-upgrade.md) and the [v0.3.0 regression matrix](docs/technical/platform/v0.3.0-regression-matrix.md) (includes 0.34 delta, Task 89; rendered editing RS-1…RS-7, Tasks 94–105).

### Added

#### Platform (egui 0.34 / eframe 0.34 — Task 89)
- **eframe / egui stack upgraded to 0.34.2** — Platform bump (0.28 → 0.31 → 0.34 for v0.3.0). **skrifa + vello_cpu** default text backend; **Phosphor 0.12**; Windows **glow** renderer retained. Migration: viewport rects (`screen_rect` → `viewport_rect` / `content_rect`), **Popup** API for menus/dropdowns, **Tooltip** API, ScrollArea edge-fade disabled globally for visual parity. See `docs/technical/platform/eframe-egui-034-upgrade.md`.
- **HarfRust validation under egui 0.34** — Complex-script cursor/selection via cluster shaping; `shape_line_clusters`, `validate_cluster_byte_ranges`, 32 shaping unit tests. Word wrap + complex script still uses egui galley only (documented limit).
- **Mutex / deadlock audit** — Cross-thread paths verified (single-instance, terminal, code-run workers, global caches); no `egui::Mutex` in Ferrite code.
- **MSRV raised to Rust 1.92** — `rust-toolchain.toml`, `package.rust-version`, CI workflows read the pinned toolchain.
- **v0.3.0 regression matrix updated** — 0.34-specific delta checks added to `docs/technical/platform/v0.3.0-regression-matrix.md`; Windows manual pass recorded (89.3–89.7).

#### Platform (egui 0.31 / eframe 0.31)
- **eframe / egui stack upgraded to 0.31.x** (Task 57) — Dependency bump from 0.28 with API migrations across themes, fonts, editor, markdown, terminal, and UI. See `docs/technical/platform/eframe-egui-031-upgrade.md`. Intended to address platform input/windowing issues tied to older winit (e.g. [#106](https://github.com/OlaProeis/Ferrite/issues/106), [#111](https://github.com/OlaProeis/Ferrite/issues/111)); confirm on target OS builds before closing.
- **Cross-platform regression matrix for the egui 0.31 upgrade** (Task 58) — `docs/technical/platform/v0.3.0-regression-matrix.md` defines stable test IDs (LAU/FILE/KBD/IME/TRM/DLG/WIN/MMD/FNT/THM) covering every egui 0.31 risk surface across Win11 / macOS-AS / macOS-Intel / Linux-X11 / Linux-Wayland with explicit release-gate criteria. Executed on Win10 as a Win11 proxy; macOS and Linux rows deferred to CI / external contributors until filled in.

#### Export — PDF & HTML
- **Native PDF export** (Tasks 60–61) — File → Export → PDF… with options for page size, margins, optional page break before H1, and link annotations. Implemented with **krilla** + **krilla-svg** (see `docs/technical/planning/pdf-export-pipeline.md`, `docs/technical/viewers/pdf-export.md`).
- **Print preview** (Task 62) — Reuses the same PDF render path as export; writes a temp PDF and opens it in the in-app **PdfViewer** tab (`docs/technical/viewers/print-preview.md`).
- **Themed HTML export** (Task 63) — Stronger parity with in-app rendering: theme-aware CSS, Mermaid as inline SVG, syntect-highlighted code blocks, export options dialog (`docs/technical/viewers/themed-html-export.md`, `docs/technical/viewers/document-export.md`).

#### Executable fenced code blocks
- **Code execution settings** (Task 64) — Editor → Code execution: master enable, shell/Python toggles, timeout (default 30s, max 300s). See `docs/technical/config/code-execution-settings.md`.
- **Run on fenced blocks** (Tasks 65–66) — **Run** control in rendered/split preview for supported languages; background worker; inline ANSI-colored output (`ansi_render` / vte-style SGR); exit status; insert output as fenced block. See `docs/technical/markdown/code-block-run.md`.
- **Timeout and Stop** (Task 67) — Hard timeout and user **Stop**; clear labels for timeout vs cancel (`docs/technical/markdown/code-block-cancellation.md`).
- **First-run consent** (Task 68) — Modal before first **Run**; queue payload until user accepts; can be skipped via Settings (`docs/technical/markdown/code-execution-consent-dialog.md`).

#### Mermaid — first wave ([#4](https://github.com/OlaProeis/Ferrite/issues/4))
- **Insert → Mermaid…** (Tasks 69–70) — Toolbar templates per diagram type; **About/Help** syntax section and snippets aligned with insert (`docs/technical/markdown/mermaid-insert-toolbar.md`, `docs/technical/mermaid/mermaid-syntax-help.md`).
- **Inline validation** (Task 71) — Parse-time errors: warning header in preview, last-good diagram fallback, squiggles in raw editor (`docs/technical/mermaid/mermaid-inline-validation.md`).
- **Flowchart shapes & style** (Task 72) — Extra shapes and `style` / classDef plumbing (`docs/technical/mermaid/flowchart-shapes-and-style.md`).
- **State diagrams: fork/join & history** (Task 73) — `<<fork>>` / `<<join>>` bars and `[H]` / `[H*]` glyphs (`docs/technical/mermaid/state-pseudostates-fork-join-history.md`).

#### Mermaid — flowchart edge routing & layout polish ([#83](https://github.com/OlaProeis/Ferrite/issues/83), FC-83a)
The native flowchart renderer (no mmdr / SVG fallback) gained several rendering passes that close the bulk of the FC-83a regression versus Mermaid Live. See `docs/technical/mermaid/flowchart-edge-obstacle-routing.md` and `docs/technical/mermaid/flowchart-layout-algorithm.md`.
- **Edge–node obstacle avoidance** — Forward edges that would otherwise pass through an unrelated node now detour around the obstacle. New `flowchart/utils.rs` helpers (`segment_intersects_rect`, `path_intersects_any`, `bezier_intersects_any`, `collect_node_obstacles`, `union_rect_bounds`) feed a multi-strategy router in `flowchart/render/edges.rs` (`route_forward_edge` → `try_orthogonal_route` → `route_via_side_corridor`). Unit-tested in `obstacle_tests`.
- **Painter sizing from actual content** — `render_flowchart` now allocates from real node/subgraph bounds via `layout_content_size` and adds horizontal padding on the side(s) where back-edges actually loop (`back_edge_horizontal_padding`; `BACK_EDGE_LOOP_MARGIN + NODE_OBSTACLE_PADDING + (lanes-1)·BACK_EDGE_LANE_SPACING`), so feedback loops are not clipped without leaving a spurious left gutter when all loops run on the right (FC-83a).
- **TD/BT layer centering** — Sugiyama cross-axis placement now centers each layer within the widest layer (`max_cross_size`), matching LR/RL behaviour, instead of centering in the full container `available_width` (which left a large empty strip on the left when the painter only allocated actual node bounds). Post-layout bounds are normalized so content starts at the layout margin.
- **Back-edge side channels** — Replaced the fixed ±40 px cubic-bezier loops with stable orthogonal routes that hug the graph bounding box at `BACK_EDGE_LOOP_MARGIN = 24 px`. Loop side is picked from source position; horizontal exits detour above/below same-row nodes when needed.
- **Parallel back-edge lanes** — `compute_back_edge_lanes` assigns distinct `BackEdgeLane { side_sign, lane_index }` slots so multiple loops targeting the same node on the same side stay visually separate (FC-83a: `E → B` and `F → B` no longer merge onto one bus). Lane spacing `BACK_EDGE_LANE_SPACING = 36 px`.
- **Inner back-edge direct path** — Lane-0 back-edges (`try_inner_back_edge_direct_path` + `inner_back_edge_path_candidates` + `try_inner_back_edge_tight_loop`) exit the source at the top-outer corner, rise vertically along the source's outer edge, and enter the target at its side-centre — instead of going horizontal-first across the trunk. Stepped-outward variants clear sibling branches; tight-loop fallback stays just outside the source. Pinned by `fc_83a_inner_e_to_b_goes_up_first`.
- **Branch parent snap (alone-on-layer)** — `align_branch_nodes_to_children` in `flowchart/layout/sugiyama.rs` shifts decision nodes with 2+ forward children onto the cross-axis barycenter of those children, matching dagre/Mermaid.js behaviour. The shift is gated to nodes that are alone on their layer so it cannot pull a branch parent onto a sibling (regression-tested via FC-83a `decide`).
- **Same-layer sibling spacing safety net** — New `resolve_layer_overlaps` pass walks every layer in cross-axis order and enforces `node_spacing.x` (or `.y` for LR/RL) between adjacent siblings via iterative half-and-half push. Fixes the coffee-machine repro in `test_md/test_flowcharts.md` (previously `C` overlapped `H` by ~68 px and `D` overlapped `G` by ~79 px at 800 px width) and protects against future regressions from subgraph clustering or custom node sizing. Pinned by `test_layout_coffee_machine_all_nodes` (per-layer no-overlap assertion).

#### Appearance & hub
- **User-configurable Ferrite accent** — Color picker in **Settings → Appearance** and **Welcome**; drives headings, selection, tabs, view mode segment, productivity hub chrome, status bar (LSP line, git branch); markdown links keep the standard link color. See `docs/technical/ui/theme-system.md`.
- **Productivity Hub polish** — Card layout, Pomodoro emphasis, floating **×** re-docks to sidebar (does not hide the hub), stable docked widths via clipped child UI, detached window respects user resize without content-driven growth or a fixed 560px width floor, scrollbar margin vs resize handle (`docs/technical/productivity/productivity-panel.md`).

#### Distribution & fonts
- **macOS Gatekeeper troubleshooting** ([#130](https://github.com/OlaProeis/Ferrite/issues/130)) — Unsigned CI `.app` on macOS 15.x: docs at `docs/install/macos.md`, index + release checklist links; quarantine / Open Anyway workarounds documented.
- **Custom font picker stability (Intel macOS)** ([#133](https://github.com/OlaProeis/Ferrite/issues/133)) — Deferred font load until explicit combo selection to avoid spurious error toast (`docs/technical/fonts/custom-font-picker-deferred-load.md`).

#### Files & session
- **Quick note workflow** (on by default, **Settings → Files**) — Pathless “scratch” tabs no longer block quit when modified; closing a modified untitled tab still prompts (Save / Don't save / Cancel); empty untitled tabs close silently; double-click an untitled tab to set a display name. Turn off in settings to restore classic save prompts for pathless tabs. Unsaved text persists via session recovery when **Restore previous session on startup** is enabled. Clean exit keeps `recovery/` content (only the crash snapshot file is cleared). See `docs/technical/config/quick-note-workflow.md`.
- **Workspace file index** — **Quick File Switcher** (Ctrl+P) and **Search in Files** (Ctrl+Shift+F) now search the **entire workspace** on a background thread, not only folders expanded in the sidebar. Incremental file batches and an animated progress bar (“Indexing… N files found”) on large trees; index rebuilds when files are created, deleted, or renamed. Same walk rules as the file tree (`node_modules`, `.git`, etc.). See [`docs/technical/files/workspace-file-index.md`](docs/technical/files/workspace-file-index.md).

#### Editor — scroll sync
- **Split-view live sync** — In markdown **Split**, optional alignment between the Ferrite raw editor and rendered preview while scrolling. Uses **source line + fraction** anchors (not scroll percentage) so code blocks and Mermaid stay aligned across different preview heights. After ~120 ms idle, one snap updates the other pane; **top/bottom** (within 5 px) snap to document edges. Detects wheel, **scrollbar drag**, and keyboard via offset delta. Controls on the semantic minimap footer: **Sync** (master, persists to settings) and **2-way** (default on: preview scroll also moves raw; off = raw → preview only). Settings: `sync_scroll_enabled` (default off), `sync_scroll_bidirectional`. See [`docs/technical/sync-scrolling.md`](docs/technical/sync-scrolling.md).
- **Mode-toggle sync (Ctrl+E)** — With sync enabled, switching **Raw ↔ Rendered** preserves position via the same hybrid top/bottom/line-mapping strategy (interpolation within large blocks). Split mode continues to use real-time sync instead of toggle-time conversion.
- **Rendered height fixup** — When viewport culling remeasures block heights (e.g. code blocks), scroll ratio is preserved on the next frame after scrolling stops to avoid layout “nudges” unrelated to sync.

#### Rendered edit session (Tasks 94–105)
Consolidated WYSIWYG editing architecture replacing per-widget focus/defer hacks. One block (heading, paragraph, list item, formatted block, or table cell) is active at a time; switching commits the previous buffer and opens the target in **one click**. Hub: [`docs/technical/markdown/rendered-edit-session.md`](docs/technical/markdown/rendered-edit-session.md); PRD: [`docs/ai-workflow/prds/prd-rendered-edit-session.md`](docs/ai-workflow/prds/prd-rendered-edit-session.md).
- **`source_epoch` widget identity** (Tasks 95, 97) — Per-tab counter bumped on external invalidation (raw edits, file reload, undo/redo, find/replace, split raw pane) but **not** on rendered block commits. Rendered TextEdit ids scoped by `editor_id` + `source_epoch` instead of `content_hash`; `content_hash` retained for viewport culling only. See [`rendered-widget-identity.md`](docs/technical/markdown/rendered-widget-identity.md), `Tab::source_epoch()` in `src/state.rs`.
- **`RenderedEditSession` coordinator** (Tasks 96–98) — `BlockRef`, tab-scoped session state machine (`src/markdown/rendered_session.rs`), `switch_to_ui` closes the previous block (`SaveIfDirty`) and queues `PendingActivation` for focus and cursor placement. Headings wired first; legacy heading-specific `rendered_focus` paths removed.
- **Paragraphs & list items** (Task 99) — Plain blocks share session buffers and the unified commit path; one-click cross-block switching among headings, paragraphs, and simple list items. Session buffers invalidate on `source_epoch` bump.
- **Formatted click-to-edit** (Task 100) — Formatted paragraphs and list items use `BlockEditState.formatted_editing` (styled display ↔ raw TextEdit); click enters edit with galley-based cursor mapping; Escape discards. Removed `FormattedItemEditState` and broken deferred blur logic. See [`rendered-edit-session-formatted.md`](docs/technical/markdown/rendered-edit-session-formatted.md).
- **Tables on session model** (Task 101) — `BlockRef::TableCell` participates in block switching; `signal_table_force_commit` commits the full table when leaving for a non-table block; Tab / Shift+Tab within a table preserves deferred table commit. See [`rendered-edit-session-tables.md`](docs/technical/markdown/rendered-edit-session-tables.md).
- **Split-view parity** (Task 102) — Rendered pane in split shares the same session and `source_epoch` as rendered-only mode (`rendered_editor_id(tab.id)`); raw-pane edits bump epoch and invalidate session buffers (RS-6). See [`rendered-edit-session-split-view.md`](docs/technical/markdown/rendered-edit-session-split-view.md).
- **Block-commit undo** (Task 103) — Keystrokes inside an active rendered block stay off the undo stack until close/switch; one logical Ctrl+Z step per block commit via `src/markdown/rendered_commit_undo.rs`. See [`rendered-edit-session-undo.md`](docs/technical/markdown/rendered-edit-session-undo.md).
- **Legacy cleanup & docs** (Tasks 104–105) — Removed `rendered_focus.rs` and remaining per-widget focus/commit dead paths. RS-1…RS-7 and TBLE-1…TBLE-3 acceptance tests documented in [`v0.3.0-regression-matrix.md`](docs/technical/platform/v0.3.0-regression-matrix.md) §3.12.

#### Localization
- **Spanish UI language** — **Español** added to the Settings / Welcome language selector (`locales/es.yaml`); system locale `es` / `es-*` detection wired through `Language::Spanish`.

#### UI iconography — Phosphor Icons
- **Phosphor icon font** — Integrated [`egui-phosphor`](https://github.com/alexbenis/egui-phosphor) **0.12.0** (egui 0.34). Regular-weight glyphs registered at startup; helpers `phosphor_font()` / `phosphor_rich_text()` and a central mapping module (`src/ui/phosphor_icons.rs`).
- **App chrome** — Ribbon, format toolbar, outline & productivity panels, terminal, settings & about, command palette, quick switcher, file tree, status bar, dialogs, title bar, tab close, theme toggle, and recovery UI now use Phosphor instead of emoji or mixed Unicode symbols.
- **Preview & viewers** — Markdown preview widgets (table alignment, list remove, code **Run** / **Stop** / status, mermaid diagram-type icons & warnings), JSON/YAML/TOML tree viewer, CSV row-count banner, Gantt done checkmarks, ER diagram PK/FK markers, and editor gutter fold carets.
- **Locale cleanup** — Removed duplicate emoji from UI strings in `en`, `de`, `es`, `ja`, and `zh_Hans` where icons are drawn separately (tree viewer toolbar, outline stats heading, CSV header labels).
- *Unchanged by design:* Git file-status badges, markdown callout body icons (Note/Tip/Warning content), and **R/S/V** view-mode segment letters.

### Changed

- **Video embeds: explicit `{{video}}` syntax required** ([#119](https://github.com/OlaProeis/Ferrite/issues/119)) — Bare YouTube/youtu.be URLs on their own line no longer auto-embed; they render as normal clickable autolinks. Use `{{video URL}}` for inline playback. Existing docs with bare links need the braced syntax to keep the player. See [`video-embed-parsing.md`](docs/technical/markdown/video-embed-parsing.md).
- **Build warnings — four-phase cleanup (Tasks 90–93)** — After the egui 0.34 upgrade, `cargo build` emitted ~268 warnings (unused imports, unused locals, deprecated egui 0.34 APIs, and `dead_code`). Four hygiene passes brought the count to **zero** with no intended behavior changes: (1) **Task 90** — `cargo fix` and manual unused-import cleanup in `app/`, `editor/ferrite/mod.rs`, `ui/mod.rs` (~55); (2) **Task 91** — unused variables, parameters, and unnecessary `mut` in central panel, title bar, Vim view, markdown widgets, terminal/productivity panels (~9); (3) **Task 92** — egui 0.34 deprecated API migration (`Ui::close_menu` → `close`, `child_ui` → `new_child`, `ComboBox::from_id_salt`, `Button::selectable`, panel `show_inside`, `Frame::corner_radius`, etc.) across terminal panel, central panel, settings, and app shell (~152); (4) **Task 93** — `dead_code` audit: surgical removals, wiring fixes, and item-level `#[allow(dead_code)]` for intentional public API (~49). Triage policy documented in [`CONTRIBUTING.md`](CONTRIBUTING.md) § `dead_code` warnings.
- **Minimum Rust version: 1.92** — Required by the egui 0.34 stack; use `rustup toolchain install 1.92.0` or rely on `rust-toolchain.toml`.
- **Undo granularity in raw mode** — Removed 500 ms time-based merging in `EditHistory`. Each `record_operations` call (typically one per dirty editor frame while typing) is now its own undo step, so Ctrl+Z steps back incrementally instead of reverting an entire fast-typing burst in one action. Replace edits (delete + insert from the same diff) still undo atomically. See `docs/technical/editor/undo-redo.md` and `docs/technical/editor/edit-history.md`.
- **Rendered mode block-commit undo** (Task 103) — Rendered WYSIWYG edits batch in session buffers until block close/switch; each commit produces **one** undo step (not one per keystroke). See [`rendered-edit-session-undo.md`](docs/technical/markdown/rendered-edit-session-undo.md).
- **Main ribbon toolbar always icon-only** — Removed the left collapse/expand control and section labels ("File", "Edit", "Tools", structured-data type name, Export text). The toolbar is now a fixed compact icon bar (28px tall); Save and Export dropdowns still show full labels inside their menus. Tooltips and keyboard shortcuts are unchanged.
- **UI icons: emoji → Phosphor** — Replaced inconsistent emoji and one-off Unicode symbols across Ferrite's chrome and rendered-view controls with the Phosphor regular set for sharper, theme-consistent glyphs at all DPI scales. Mixed icon+text labels use separate Phosphor and proportional labels (or painter dual-font rendering) so glyphs render reliably; window titles stay text-only.

### Fixed

- **CRITICAL: Smart-paste of mixed-script text crashes Ferrite (`STATUS_STACK_BUFFER_OVERRUN` / `0xc0000409`)** — Pasting any text whose first colon is followed by a multi-byte UTF-8 codepoint (e.g. `Hebrew: שלום עולם`, `Bengali: আমি বাংলায়`, `Hindi: नमस्ते`, `note: 你好`, `emoji: 👨‍👩‍👧`) aborted the process in release builds (`panic = "abort"`). Root cause was `FerriteApp::is_url` in `src/app/input_handling.rs` doing `&s[colon_pos..colon_pos + 3]` to look for `://`, which panicked when `colon_pos + 3` landed on a non-char-boundary inside a 2-/3-/4-byte UTF-8 codepoint. The smart-paste pipeline (`consume_smart_paste`) calls `is_url` / `is_image_url` for *every* paste event to decide whether to wrap the URL in a markdown link or image, so any paste containing a mixed-script line tripped the panic. Fixed by replacing the direct slice with `s.get(colon_pos..colon_pos + 3) == Some("://")`, which returns `None` instead of panicking on a non-char-boundary range. Pinned by 5 regression tests (`is_url_does_not_panic_on_mixed_script_text`, `is_image_url_does_not_panic_on_mixed_script_text`, plus URL/image-URL positive coverage). Tracked as Issue **I-3** in the v0.3.0 regression matrix; release-gate-S1 → resolved.
- **Split / rendered view: only the first of consecutive fenced code blocks visible** ([#129](https://github.com/OlaProeis/Ferrite/issues/129)) — Viewport/layout interaction hid later blocks until edits; fixed per `docs/technical/markdown/consecutive-fenced-blocks-fix.md` (Task 83).
- **Empty markdown table cells hard to focus / edit** ([#131](https://github.com/OlaProeis/Ferrite/issues/131)) — Hit targets and Tab / Shift+Tab navigation for empty cells (Task 84); see `docs/technical/markdown/table-cell-focus-navigation.md`.
- **Rendered / split WYSIWYG: double-click required to switch blocks** (Tasks 94–101) — After editing a heading, paragraph, list item, formatted block, or table cell, the first click on another block often only defocused the active `TextEdit`; a second click was needed to focus the target. Root cause: scattered per-widget defer/commit logic racing with egui focus and `content_hash`-scoped widget id remaps. Fixed by `RenderedEditSession::switch_to_ui`: one click closes the active block (commit if dirty) and opens the target with correct cursor (RS-1, RS-4, RS-5). See [`rendered-edit-session.md`](docs/technical/markdown/rendered-edit-session.md).
- **Cursor flash or disappear while typing in rendered headings** (Tasks 95–97) — `ui.push_id(content_hash, …)` remapped all TextEdit ids whenever the source changed during a focus transition, destroying caret state mid-session. Stable ids under `source_epoch` keep the caret visible while typing (RS-2). See [`rendered-widget-identity.md`](docs/technical/markdown/rendered-widget-identity.md).
- **Formatted list/paragraph stuck in raw edit mode after clicking away** (Task 94) — Click-to-edit blocks with inline formatting (`**bold**`, etc.) could remain in raw TextEdit after blur because `formatted_exit_should_save` deferred on the blur frame but was never re-checked. Phase 0 hotfix plus full session migration (Task 100): immediate save/exit on dismiss; `formatted_editing` cleared on switch (RS-3). See [`rendered-edit-session-formatted.md`](docs/technical/markdown/rendered-edit-session-formatted.md).
- **Rendered / split tables: two clicks to edit another cell after typing** — After editing a cell, the first click on another cell (same table or a different table in the file) often did nothing; a second click was required. Fixed initially with `TableGlobalFocus` and pointer-down activation (Task 84); **superseded in v0.3.0** by session-integrated table cells (`BlockRef::TableCell`, `signal_table_force_commit` on cross-block exit). See [`table-cell-focus-navigation.md`](docs/technical/markdown/table-cell-focus-navigation.md), [`rendered-edit-session-tables.md`](docs/technical/markdown/rendered-edit-session-tables.md).
- **Quick file switcher (Ctrl+P) search quality** — Workspace quick open now tokenizes paths on `-`, `_`, `.`, and path separators so queries like `tables` match `test_tables.md` and `box` matches `test_box_drawing.md`. Search includes both indexed tree files and recent files (so unexpanded folders still match files you have opened recently). Replaced loose full-path fuzzy matching and the +100 recent-file score boost that ranked unrelated recent files above real matches. See `src/ui/quick_switcher.rs`.
- **Frontmatter panel stale after tab switch** — The FM tab could show the previous file’s fields, report “No frontmatter detected” on files that had YAML, or splice the wrong body when **Add frontmatter** was clicked. Caused by caching on `content_version` alone (each tab’s counter starts at `0`). Fixed by keying the cache on `(tab_id, content_version)` with regression tests. See `docs/technical/ui/frontmatter-panel.md` (*Caching*).
- **Rendered / split scroll “ghost snap” with sync off** — Stale `pending_scroll_*` from prior split sync or mode-toggle could still move the preview after scrolling stopped when **Sync scroll** was disabled. Turning sync off now clears tab pending targets and resets per-tab `SyncScrollState`; rendered mode only applies programmatic scroll when sync is on. See [`docs/technical/sync-scrolling.md`](docs/technical/sync-scrolling.md).
- **Split 2-way sync: preview jumped up when scrolling to bottom** — Rendered→raw top/bottom idle snap incorrectly wrote `tab.pending_scroll_offset`, which the **preview** pane consumes on the next frame (raw max scroll is much smaller than preview max on code-block-heavy docs). Top/bottom snaps from the rendered pane now use `SyncScrollState::set_raw_target()` → `EditorWidget::pending_sync_scroll_offset`; middle-of-document sync still uses `pending_scroll_anchor`. Raw→preview path unchanged (`pending_scroll_offset` for preview). See [`docs/technical/sync-scrolling.md`](docs/technical/sync-scrolling.md) § Split-view scroll delivery.
- **Crash recovery dropped file opened on cold start** — After a crash or forced exit, double-clicking a file while Ferrite was closed showed the session recovery dialog, but choosing **Restore session** only restored the previous session and did not open the file the user had just launched. Startup paths from CLI / file association are now deferred until the user answers the dialog, then opened afterward (existing tabs with the same path are focused, not duplicated). See `docs/technical/files/session-persistence.md`.
- **Recovery / autosave files could bleed across tabs (cross-tab data loss)** (Task 106) — Recovery JSON and `untitled_*.autosave` files persist across launches, but `tab_id` is reset on every launch, so a leftover recovery file (e.g. an untitled `asdasd` buffer with `tab_id=10` from a previous session) could silently apply to an unrelated path-backed tab assigned the same id this session — and a save would overwrite the real file. Recovery and autosave now require **path-and-disk-hash identity** (`RecoveryContent.path` / `original_content_hash`, `AutoSaveMetadata.disk_content_hash`) before they are applied. Mismatches are rejected and emit `session_recovery_identity_mismatch` diag events; legacy pre-task-106 files (no identity) keep the historical "tab id only" matching for upgraders. When the recovery file's identity matches but the buffer differs from current disk, the central panel now renders a non-blocking **Recovered content differs from this file on disk** banner above the editor with **Keep Recovered** / **Reload from Disk** actions (editing remains unblocked). `prune_stale_recovery_files` extends to `untitled_<id>.md.autosave`. See `docs/technical/files/session-persistence.md` § Identity-Gated Recovery.
- **CRITICAL: Restored recovery snapshots dropped all edits on the second crash cycle (Task 106.6 — disk-hash anchoring)** — After clicking **Restore** on the session-recovery dialog, the new tab was built via `Tab::with_file(path, recovered_content)`, which sets **both** `tab.content` and `tab.original_content` to the recovered buffer. That broke the tab's identity link to disk: `is_modified()` returned `false`, `disk_content_hash()` hashed the recovered buffer, and the next crash snapshot wrote that wrong hash into `recovery/<id>.json::original_content_hash`. On the *next* launch, Layer-3 identity gating in `AppState::try_apply_recovery` correctly rejected the poisoned recovery (disk hash didn't match the stored `original_content_hash`), falling back to disk content — silently discarding every edit made since the previous Restore. Reproduces as: edit raw → kill → recover (ok) → edit rendered → kill → recover (jumps back to pre-first-edit, both edits gone). `restore_from_session_result` now splits the recovery branch: pure `ResolvedContent::Recovered` keeps existing behaviour (disk == content or disk unreadable, both safe), while `ResolvedContent::RecoveredWithDiskDivergence` constructs the tab from `on_disk_content` and swaps in the recovered buffer via `set_content` — so `original_content` stays anchored to disk, `disk_content_hash()` matches the live file, and the next snapshot's `original_content_hash` is correct. Bonus: Ctrl+Z after Restore now walks back to disk content as one logical step. Regression tests: `test_restore_with_divergence_anchors_original_to_disk`, `test_restore_then_edit_keeps_disk_hash_anchor` in `src/state.rs`. See `docs/technical/files/session-persistence.md` § Disk-hash anchoring across recovery cycles.
- **Export menu double icons (PDF, Print preview)** — Locale strings still contained emoji while the ribbon already prefixed Phosphor icons; stripped duplicate glyphs from export menu labels in all locale files.
- **Outline panel tab selector layout** — Phosphor icons in tab labels broke hit-testing when allocated via nested `allocate_ui_at_rect`; fixed with painter-based dual-font tab labels (`paint_tab_label`) so icons and text stay centered and clickable.
- **Mermaid flowcharts shifted right with a large left gap** ([#83](https://github.com/OlaProeis/Ferrite/issues/83), FC-83a) — TD/BT diagrams with feedback loops (e.g. `test_md/test_mermaid_issue_83.md`) appeared right-aligned inside the diagram frame. Root cause: layers were centered in `available_width` while the renderer sized to actual node bounds, plus symmetric back-edge padding offset content left. Fixed by centering TD/BT layers on `max_cross_size`, normalizing layout to the margin, and applying back-edge padding only on sides that need loop clearance. Pinned by `test_fc_83a_layout_has_all_nodes` (min_x at margin) and `fc_83a_back_edge_padding_is_right_only`.
- **Multi-cursor copy / cut only copied the primary selection** — With multiple cursors, each with a range, Ctrl+C (and cut) put only the primary line on the clipboard. `selected_text()` now joins every non-empty selection (top-to-bottom, newline-separated, VS Code-style); copy/cut handlers use `has_any_selection()`; cut marks all affected lines dirty for syntax highlighting. Regression test: `test_selected_text_multi_cursor` in `src/editor/ferrite/editor.rs`.
- **Search in Files panel grew to full window height** — Opening **Search in Files** (Ctrl+Shift+F) started small then expanded frame-by-frame as results loaded (egui `Window` / `Resize` grows to `last_content_size` each frame, which reads as a slow animation even with `animation_time = 0`). Results now scroll inside a fixed-height region; max height capped at 480px (default 320px); window fade in/out disabled. See `src/ui/search.rs`, `src/ui/window.rs` (`search_panel_constraints`).
- **Detached Productivity Hub fought resize and snapped width** — Shrinking the floating hub felt animated because wide content re-expanded the window every frame and `max_size` enforced a 560px width floor from dock width. Removed the floor; clipped scrollable inner content (same pattern as the docked sidebar); viewport-based max size only; fade in/out disabled. A separate OS window on another monitor (true pop-out) is not in v0.3.0; terminal pop-out (`show_viewport_immediate`) is the precedent for a follow-up. See `src/ui/productivity_panel.rs`.
- **CSV rendered view: long cell text overflowed column bounds** — The 50-character cap did not guarantee fit within the fixed column pixel width (common with long numeric strings), so text spilled into neighbouring columns or past the table edge before ellipsis appeared. Rendered cells now use `truncate_cell_to_pixel_width()` (font-metrics binary search + `...`) and a painter clip rect while keeping the existing per-cell `allocate_exact_size` column layout; hover tooltips still show the full value. See `src/markdown/csv_viewer.rs` (`render_row_cells`), [`docs/technical/viewers/csv-viewer.md`](docs/technical/viewers/csv-viewer.md).
- **Per-document view mode (Raw / Split / Rendered) not restored on reopen** — Closing a tab and opening the same file again always opened in the global **Default view mode** (e.g. Raw), even after switching to Split. Root cause: `open_file` ignored saved `TabInfo` in `last_open_tabs`, closing a tab dropped that file’s entry on the next settings save, and title-bar view changes were not persisted. Reopen now restores `view_mode` and `split_ratio` per path; closed tabs upsert into `last_open_tabs`; settings merge open tabs without erasing closed-file state. See [`docs/technical/view-mode-persistence.md`](docs/technical/view-mode-persistence.md).
- **Quick note workflow: closing untitled tabs with content did not prompt to save** — With **Quick note workflow** enabled (default), save prompts were suppressed for all pathless tabs, so closing a modified untitled tab discarded content silently even though quitting the app correctly stayed frictionless. `Tab::should_prompt_to_save` now takes a `SavePromptContext`: **tab close** (×, Ctrl+W) still shows the unsaved-changes dialog (Save / Don't save / Cancel) for modified untitled buffers; **app exit** continues to skip the dialog and rely on session recovery. Saved files on disk are unchanged. See [`docs/technical/config/quick-note-workflow.md`](docs/technical/config/quick-note-workflow.md).
- **Document nav buttons visible above modal overlays** — The scroll-to top/middle/bottom controls (shown on hover in raw and rendered editors) painted on top of the Quick File Switcher (Ctrl+P), command palette, and Search in Files panel because both used `egui::Order::Foreground`. Nav buttons now use `Order::Middle` (below modal overlays) and are suppressed while any of those panels is open. See `src/ui/nav_buttons.rs`, `src/app/central_panel.rs`.
- **Rendered / split: Ctrl+Home and Ctrl+End jumped within the active block** — Inline `TextEdit` widgets in rendered preview consumed those keys, moving the caret to the start/end of the current block instead of scrolling the document. Intercepted at the `ScrollArea` level in `MarkdownEditor::show_rendered_editor` (Raw mode was already correct via FerriteEditor). Contributed by [@moabtools](https://github.com/moabtools) in [PR #137](https://github.com/OlaProeis/Ferrite/pull/137).
- **Status-bar Help (`?`) vs bottom-right resize** (I-1, WIN-5) — Dragging from the bottom-right corner to resize no longer opened About/Help on release. Foreground resize click guards (`consume_clicks_in_resize_zones`) and `WindowResizeState::blocks_widget_clicks()` prevent edge widgets from stealing resize clicks. See [`docs/technical/platform/window-resize.md`](docs/technical/platform/window-resize.md).
- **Integrated terminal: CJK paste / input local-echo** (I-2, TRM-3) — Pasting or typing CJK text (e.g. Chinese) into the integrated terminal showed `????` on the prompt line while the shell still received correct UTF-8 and error output displayed the real characters (Windows PSReadLine/cmd echoed with the legacy console code page). Fixed by initializing UTF-8 when spawning shells in `src/terminal/pty.rs` (PowerShell: `[Console]::InputEncoding`, `[Console]::OutputEncoding`, `$OutputEncoding`, `chcp 65001`; cmd: `chcp 65001`), and lazy-loading CJK fonts when the terminal sends CJK input so echoed glyphs render in the monospace grid. **Open a new terminal tab** to pick up the startup script — existing sessions are not retrofitted. See [`docs/technical/terminal/terminal-cjk-wide-chars.md`](docs/technical/terminal/terminal-cjk-wide-chars.md).
- **Rendered view: scroll jump when toggling task list checkboxes** — Clicking `- [ ]` / `- [x]` checkboxes mid-document could nudge the preview up or down even though the user had not scrolled. Root cause: the one-character source change invalidated viewport culling (`content_hash` mismatch → bootstrap remeasure with different `total_height`), while `pointer.any_down()` during the click started the scroll-cooldown window that suppressed height fixup. Fixed by reusing culling layout when block `(start_line, end_line)` structure is unchanged, refreshing `content_hash` without remeasuring, and treating only wheel input or scrollbar drag as active scroll (not checkbox clicks). See [`docs/technical/markdown/task-list-checkbox.md`](docs/technical/markdown/task-list-checkbox.md), [`docs/technical/markdown/rendered-view-viewport-culling.md`](docs/technical/markdown/rendered-view-viewport-culling.md), [`docs/technical/sync-scrolling.md`](docs/technical/sync-scrolling.md).

## [0.2.9] - 2026-04-23

Hotfix release for four critical v0.2.8 regressions. No new features — upgrade
strongly recommended.

### Fixed

- **Crash in Split / Rendered view on empty documents** ([#127](https://github.com/OlaProeis/Ferrite/issues/127)) — The WYSIWYG renderer's viewport-culling bootstrap used an inclusive range `first_vis..=last_vis` that, when the document had zero blocks, iterated once and indexed `doc.root.children[0]`, aborting with "index out of bounds". Switched to a half-open range so empty documents render as a no-op. This was reproducible by launching Ferrite with Split set as the default view mode, or by clicking the Split/Rendered button on any freshly-created untitled tab.
- **CRITICAL: No unsaved-changes indicator and no save prompt on close, leading to silent data loss** — Edits made through the raw FerriteEditor wrote the new content into `tab.content` but never bumped `content_version`, so the cached `is_modified()` kept returning its initial `false`. Result: the title bar never showed the `*` dirty mark, Ctrl+W / window close skipped the "Save changes?" dialog, and auto-save never fired. Fixed by routing raw-mode edits through `prepare_undo_snapshot_hashed` + `record_edit_from_snapshot`, and by centralizing `content_version` bumps inside `record_edit_from_snapshot` / `set_content` so every edit path (raw, rendered, tree viewer) invalidates the cache.
- **CRITICAL: Undo / redo not working — "Nothing to undo" after typing** — The FerriteEditor maintains its own internal edit state, but `handle_undo` / `handle_redo` (the Ctrl+Z / Ctrl+Y keyboard handlers) read from `tab.edit_history`, which received no operations from raw-mode edits. Fixed by diffing the pre-edit snapshot against the post-edit content on every frame where FerriteEditor reports `is_content_dirty()` and recording the resulting ops onto `tab.edit_history`.
- **Selection invisible in Light mode** ([#121](https://github.com/OlaProeis/Ferrite/issues/121)) — FerriteEditor draws the selection rectangle *on top of* the text galley, so the fill has to stay partly transparent (otherwise selected text would disappear behind a solid rectangle). In Light mode the theme's selection colour `(215, 230, 250)` composited at ~40% alpha over white collapsed to essentially white, making the selection invisible. Bumped `BaseColors::light().selected` to a more saturated blue `(100, 170, 245)` that stays visible at reduced alpha while still looking at home as a light-theme widget highlight.
- **Document side panel tab labels overlapping at default width** — The Outline/Stats/Links/FM/Hub tabs split `available_width / 5` per tab, which clipped every label at the previous 200 px default. Raised the default panel width to 300 px and the minimum to 260 px so all five tab labels render in full. Existing users with a persisted `outline_width` below 260 are auto-migrated to 260 on next launch by the settings validator.

## [0.2.8] - 2026-04-14

### Added

#### Command Palette ([#59](https://github.com/OlaProeis/Ferrite/issues/59))
- **Alt+Space command launcher** - Searchable command palette with fuzzy search across all available actions. Shows recently used commands first when empty, category-grouped browsing, keyboard shortcut hints per command. Configurable shortcut (default Alt+Space, alternative Ctrl+Shift+P selectable on Welcome page). Replaces the need for traditional menus — all ribbon and keyboard actions are discoverable through the palette.
  - **Platform-specific Alt+Space suppression** - On Windows, a thread-level keyboard hook (`WH_KEYBOARD`) intercepts Alt+Space before it reaches the OS window manager, preventing the system menu (Restore/Move/Size/Close) from appearing. No-op on macOS/Linux.
  - **Deferred command dispatch** - Palette commands are dispatched after render (same phase as keyboard shortcuts) to prevent mid-render state mutations that caused crashes with commands like Toggle View Mode.
  - **Open/Close Workspace** - Added to command palette as palette-only commands (no default keyboard shortcut).

#### Tab Interactions ([#118](https://github.com/OlaProeis/Ferrite/issues/118))
- **Middle-click to close tabs** - Middle-clicking a tab closes it, matching standard behavior in browsers and other tabbed applications.

#### Rendered View Performance ([#105](https://github.com/OlaProeis/Ferrite/issues/105))
*Addresses slow/unusable rendered view on large documents (6k+ lines, 50k+ words).*

- **Markdown AST caching** - Cache parsed `MarkdownDocument` using blake3 content hash. Only re-parses when content actually changes instead of 60×/second.
- **Rendered view viewport culling** - `.show_viewport()` with 500px overscan buffer. Off-screen blocks get `ui.allocate_space()` instead of full rendering. Reduces per-frame work from O(N blocks) to O(visible blocks).
- **Block-level height cache** - LRU cache of measured heights per rendered block keyed on content hash. Enables accurate scrollbar positioning with viewport culling.
- **Lazy block height estimation** - Heuristic heights for unmeasured blocks, render budget cap (max 20 blocks/frame), progressive refinement. Initial lag under 100ms for 10K+ block files.

#### Editor Performance
- **Uniform height mode for large files** - Auto-enabled for 100K+ line files: O(1) line positioning, no O(N) `cumulative_heights` vector, force-disabled word wrap above threshold.
- **Smarter LineCache invalidation and scaling** - Targeted `invalidate_range(start, end)` evicts only affected lines instead of full cache clear. Dynamic `max_entries(visible_lines)` scales cache with viewport. 80%+ hit rate for unchanged regions after edits.
- **Per-frame O(N) elimination** - 7 per-frame O(N) operations on `tab.content` cached via `content_version` counter: `TextStats::from_text()`, `tab.title()/is_modified()` (blake3 hash), save button, CJK/complex script font detection, auto-save tab loop, frontmatter panel content clone, MarkdownEditor content clone.
- **Background thread file loading** - Files ≥5MB load on a background thread with progress bar, spinner, MB loaded/total, and cancellation on tab close. UI remains responsive at 60fps during load.

#### Viewer Performance
- **CSV raw view per-frame allocation fix** - `show_raw_view()` called `self.content.to_string()` every frame. Fixed with blake3 hash-guarded `raw_view_text` cache.
- **TreeViewer parse and raw view caching** - Two blake3-guarded caches: raw view text cache (skip per-frame `to_string()`), parsed tree cache (skip per-frame `parse_structured_content()`). Supports JSON/YAML/TOML.
- **Central panel undo content clone elimination** - Removed per-frame `tab.content.clone()` for undo recording; all modes use `Tab::edit_history` with blake3 hash-based snapshot elision (`prepare_undo_snapshot_hashed`). *(v0.3.0: time-based undo grouping removed — see [0.3.0] Changed.)*

#### Unicode & Complex Script Support (Phase 2: Text Shaping Engine)
*Depends on: Phase 1 font loading from v0.2.7*

- **HarfRust integration for FerriteEditor** - Integrated [HarfRust](https://github.com/harfbuzz/harfrust) (pure-Rust HarfBuzz port, v0.5.2+) for correctly positioned, contextually-formed glyphs for Arabic, Bengali, Devanagari, Tamil, and other complex scripts.
- **Shaped galley cache** - Extended `LineCache` to store shaped text runs (glyph IDs + positions) keyed on content+font+width. LRU eviction with invalidation on content/font/viewport changes.
- **Grapheme-cluster-aware cursor** - Replaced character-based cursor movement with grapheme-cluster-aware navigation using `unicode-segmentation`. Correct stepping over Bengali conjuncts, Korean jamo, emoji ZWJ sequences.
- **Shaped text measurement** - Word wrap, line width, scroll offset, cursor/mouse positioning, and selection rendering all use shaped advance widths for complex-script lines.

#### Image & PDF Viewer Tabs ([#108](https://github.com/OlaProeis/Ferrite/issues/108))
- **Image viewer tabs** - Open PNG, JPEG, GIF, WebP, BMP files in a dedicated viewer tab with zoom (Ctrl+scroll), fit-to-window, metadata display (dimensions, format, file size).
- **PDF viewer tab** - Open PDF files using [hayro](https://github.com/LaurenzV/hayro) (pure Rust PDF renderer). Page navigation, zoom, texture caching per page.

#### Markdown Rendering Settings
- **Strict line breaks setting** - "Strict line breaks" toggle in Settings → Editor (default: off). When enabled, single newlines render as hard `<br>` breaks (Obsidian model). Also available on the Welcome page.

### Fixed

- **macOS .md file association** ([#102](https://github.com/OlaProeis/Ferrite/issues/102)) - Added `UTImportedTypeDeclarations` block to `info_plist_ext.xml` to properly declare the `net.daringfireball.markdown` UTI. This enables opening markdown files from Finder via "Open With Ferrite" or double-clicking when Ferrite is the default application.
- **Windows IME candidate box positioning** ([#103](https://github.com/OlaProeis/Ferrite/issues/103), [#15](https://github.com/OlaProeis/Ferrite/issues/15)) - Applied `layer_transform_to_global()` to `IMEOutput` coordinates so the OS receives correct screen coordinates for the candidate popup.
- **Double-dash setext headings and line collapsing** - Extended `fix_false_setext_headings()` to handle `--` (not just `-`). Preprocessing for `\n-- ` line breaks while preserving `---` horizontal rules and YAML frontmatter.
- **No space between paragraphs in rendered view** ([#109](https://github.com/OlaProeis/Ferrite/issues/109)) - Added proper paragraph spacing after paragraph blocks. Cumulative heights updated for accurate scrollbar.
- **Trailing spaces on plain text paragraphs** - Plain paragraph WYSIWYG editing dropped trailing spaces due to per-frame re-initialization from AST. Fixed with persistent egui edit buffer (keyed by `node.start_line`).
- **Search highlight positioning in markdown tables + z-order** - Fixed find/render coordinate mapping for table cells. Resolved z-order stacking where Jump to menu rendered above Find and Search panels.
- **Search highlight misalignment after document edits** - Recompute match positions on buffer mutations. Version/hash-based auto-refresh for highlight state.
- **Terminal CJK double-width character rendering** ([#110](https://github.com/OlaProeis/Ferrite/issues/110)) - Added `unicode-width` crate. `put_char()` advances cursor by 2 for wide chars with continuation markers. Renderer draws wide chars spanning 2 cell widths. Selection snaps to wide char boundaries.
- **Windows 11 borderless window UI offset** ([#112](https://github.com/OlaProeis/Ferrite/issues/112)) - Added `.with_transparent(true)` to `ViewportBuilder` as DWM compositing workaround for Intel HD 4600 GPU rendering offset in borderless mode.
- **Scrollbar not resetting when switching documents** ([#113](https://github.com/OlaProeis/Ferrite/issues/113)) - Scoped central-panel editor/preview widget IDs with `tab.id` to prevent egui `ScrollArea` state leaking across tab switches.
- **Strikethrough and inline formatting lost in tables** ([#117](https://github.com/OlaProeis/Ferrite/issues/117)) - Table cells containing `~~strikethrough~~`, `**bold**`, `*italic*`, or `***bold italic***` markdown lost their formatting during parsing/serialization because `text_content()` stripped inline markup. Replaced with `serialize_inline_content()` in both `serialize_table` and `TableData::from_node` to preserve formatting through round-trip. Additionally, table cells now render inline markdown as formatted rich text (bold, italic, strikethrough, inline code) using a custom `LayoutJob`-based parser. Click a cell to switch to raw markdown editing; click away to see rendered formatting. Supports full nesting (e.g., `**~~bold struck~~**`, `***~~triple~~***`).
- **Linux Cinnamon file dialog detection** ([#116](https://github.com/OlaProeis/Ferrite/issues/116)) - Linux Mint Cinnamon (`XDG_CURRENT_DESKTOP=X-Cinnamon`) was not recognized as a native desktop, causing unnecessary portal fallback. Added `x-cinnamon` to native desktop detection list, updated portal install instructions to recommend `xdg-desktop-portal-xapp`/`gtk` for Cinnamon, and fixed dialog cancellation being misclassified as a portal failure.
- **Custom font crash on Linux** ([#114](https://github.com/OlaProeis/Ferrite/issues/114)) - Selecting certain system fonts (font collections, corrupt files, unsupported formats) crashed the app via epaint panic. Added TTF/OTF magic-byte validation rejecting `.ttc` collections, WOFF, Type 1, and corrupt data. Wrapped font loading in `catch_unwind` as safety net. On failure, gracefully falls back to Inter font with toast notification. Also fixed HarfRust text shaping for custom fonts (`FONT_CUSTOM` case was missing from `ttf_bytes_for_font_id_shaping`).

## [0.2.7] - 2026-03-11

### Added

#### Markdown Linking
- **Wikilinks support** ([#1](https://github.com/OlaProeis/Ferrite/issues/1)) - `[[target]]` and `[[target|display]]` syntax with relative path resolution, spaces in filenames, click-to-navigate, same-folder-first tie-breaker, ambiguity prompting
- **Backlinks panel** - Panel showing files linking to the current document; graph-based indexing for workspaces >50 files; click-to-navigate; detects both `[[wikilinks]]` and `[markdown](links)`

#### Content Blocks
- **GitHub-style callouts** - `> [!NOTE]`, `> [!TIP]`, `> [!WARNING]`, `> [!CAUTION]`, `> [!IMPORTANT]` with color-coded rendering, custom titles, and collapsible state (`> [!NOTE]-`)

#### Zoom
- **Ctrl+Scroll Wheel zoom** ([#85](https://github.com/OlaProeis/Ferrite/issues/85)) - Ctrl+Mouse Wheel mapped to `egui::gui_zoom` (same as Ctrl++/Ctrl+-). Added `ZoomIn`/`ZoomOut`/`ResetZoom` as shortcut commands with keyboard bindings.

#### Check for Updates
- **Manual Check for Updates** - Settings → About section with button to check GitHub Releases API; shows up-to-date, update available with download link, or error; user-initiated only (offline-first)
- **Security hardening** - Response URL validated against GitHub releases prefix; TLS via rustls (pure Rust)

#### Unicode & Complex Script Support
- **Lazy font loading for complex scripts** - Extends the CJK lazy-loading system to cover 22 Unicode ranges across 11 script families: Arabic (5 sub-ranges), Bengali, Devanagari, Thai, Hebrew, Tamil, Georgian, Armenian, Ethiopic, other Indic (Gujarati, Gurmukhi, Kannada, Malayalam, Telugu), and Southeast Asian (Myanmar, Khmer, Sinhala). System fonts are loaded on demand when script characters are detected in file content or IME input (~1-5MB per script vs ~15-20MB for CJK). No new dependencies.
- **Script detection utility** - `detect_complex_scripts()` and `needs_complex_script_fonts()` with 17 unit tests covering all script families and boundary cases; used to trigger lazy font loading.
- **Complex script font preferences** - Settings → Appearance → Additional Scripts section for pre-selecting fonts per script (Arabic, Bengali, Devanagari, Thai, Hebrew, Tamil, Georgian, Armenian, Ethiopic, Other Indic, Southeast Asian). User preferences are tried first before platform defaults; persisted in config; fonts load on-demand when files with those scripts are opened.

#### Large File & Performance
- **Large file detection** - Files >10MB on open show non-blocking performance warning toast
- **Lazy CSV row parsing** - Large CSV/TSV files (≥1MB) now use byte-offset row indexing instead of parsing all rows into memory. Only visible rows (~200) are parsed on demand with viewport caching. For a 1M-row CSV, reduces additional memory from ~100-200MB to ~8MB. Small files (<1MB) now use cached full parse (previously re-parsed every frame)

#### Window & File Handling
- **Single-instance protocol** - Double-clicking files (file tree or OS/Explorer) opens them as tabs in the existing Ferrite window instead of spawning new processes; lock file + TCP IPC with background accept thread for instant response

#### PortableApps.com Support
- **PortableApps.com Format packaging** - Full PAF-compliant portable distribution (`FerriteMDPortable_x.y.z_English.paf.exe`). Stores all settings in `Data\settings\` via the PAF launcher — no registry writes, no AppData modifications. Compatible with the PortableApps.com Platform menu.
- **`FERRITE_DATA_DIR` environment variable** - New config directory override via env var, enabling external launchers (PortableApps.com, custom wrappers) to redirect settings storage. Checked before `portable/` folder detection; fully backward-compatible with existing portable and standard installs.
- **Automated PAF build in CI** - Release workflow now builds and signs the `.paf.exe` installer alongside the portable zip and MSI. Version, icons, and metadata are derived automatically from the git tag.

#### Nix/NixOS Support
- **Official Nix flake** - First-class `flake.nix` for reproducible builds and development shells. Supports `nix run github:OlaProeis/Ferrite`, `nix build .#ferrite`, and `nix develop` with Rust toolchain + platform dependencies. Targets x86_64-linux, aarch64-linux, x86_64-darwin, aarch64-darwin. Includes declarative NixOS/Home Manager usage example. Contributed by [@liuxiaopai-ai](https://github.com/liuxiaopai-ai) ([PR #92](https://github.com/OlaProeis/Ferrite/pull/92)).
- **Nix CI workflow** - GitHub Actions workflow (`.github/workflows/nix.yml`) evaluates package outputs for all supported systems and runs `nix flake check` on Linux.

#### Installer (Windows MSI)
- **File associations** - Optional per-extension file type registration (.md, .markdown, .txt, .json, .yaml, .yml, .toml, .csv, .tsv) via OpenWithProgids; adds Ferrite to "Open With" menu and Windows Default Apps settings without overriding existing defaults
- **Explorer context menu** - Optional "Open with Ferrite" right-click entry for files and "Open Folder with Ferrite" for directories (including folder background)
- **Add to System PATH** - Optional PATH entry so `ferrite` can be run from any terminal; cleanly removed on uninstall
- **Desktop shortcut** - Optional desktop shortcut alongside the existing Start Menu shortcut
- **Feature selection UI** - Installer now uses WixUI_FeatureTree with a customization page where users can toggle each feature group independently
- **Launch after install** - "Launch Ferrite" checkbox on the installer exit dialog (checked by default)

#### Table Editing
- **Table background & layout fix** - Replaced pre-painted row backgrounds (which used pre-measured heights causing misalignment) with the Shape::Noop placeholder technique (same approach as egui's Frame). Backgrounds are now painted after content using actual rendered row dimensions, eliminating gaps, overlap, and text rendering outside row bounds. Fixed cell layout direction from inherited `left_to_right` to explicit `top_down` so vertical padding works correctly.
- **Column resizing** - Drag vertical column separators to resize adjacent columns. Cursor changes to resize-horizontal on hover; visual guide line during drag. Custom widths persist in egui memory per table and scale proportionally on window resize. Double-click a separator to reset all columns to auto-calculated widths.

#### Editing Modes
- **Vim mode** - Optional Vim-style modal editing with Normal/Insert/Visual modes. Essential Vim commands: hjkl movement, dd (delete line), yy (yank), p (paste), /search, v/V (visual selection). Mode indicator in status bar ([NORMAL]/[INSERT]/[VISUAL]). Toggle in Settings → Editor. Ctrl+ shortcuts still work globally when Vim mode is active.

#### Welcome View
- **Welcome view on first run** - Welcome tab on first launch with configuration for theme, language, editor settings (word wrap, line numbers, minimap, bracket matching, syntax highlighting), max line width, CJK font preference, and auto-save. Only shown when no CLI paths and no session-restored tabs. Contributed by [@blizzard007dev](https://github.com/blizzard007dev) ([PR #80](https://github.com/OlaProeis/Ferrite/pull/80)).

#### Frontmatter Editor ([#94](https://github.com/OlaProeis/Ferrite/issues/94))
- **Visual frontmatter panel** - FM tab in outline panel for editing YAML frontmatter as key-value pairs with form-based interface, bidirectional sync with source
- **Basic field type support** - String, date, and list (tags with chip UI) field types with appropriate input widgets

#### UI Declutter & Edge Toggles
- **Format toolbar moved to editor bottom** - Markdown formatting buttons (bold, italic, code, headings, lists, etc.) moved from ribbon to a collapsible toolbar at the bottom of the raw editor area. Visible in Raw and Split modes for markdown files. Collapse/expand via chevron toggle.
- **Side panel toggle strip** - Replaced separate Outline and Productivity Hub ribbon buttons with a thin toggle strip on the right edge of the editor. Click to open/close the side panel (Outline, Statistics, Backlinks, Productivity Hub tabs).

#### Localization
- **German and Japanese in Settings** - Deutsch and 日本語 now available in Settings → Appearance → Language (locale files already existed)

### Changed

#### Editing
- **Keep text selected after formatting** ([#72](https://github.com/OlaProeis/Ferrite/issues/72)) - Bold, Italic, and other formatting operations now preserve both selection and editor focus. Users can chain formatting operations (e.g. Bold → Italic) without reselecting text.

#### Settings
- **Default maximum line width changed to 100 characters** - The default `max_line_width` setting is now 100 characters (was "Off"). This provides a comfortable reading width out of the box, especially for zen mode, while still allowing users to change it to Off, 80, 120, or a custom width.

#### Refactoring
- **Flowchart modular refactor** - Split monolithic `flowchart.rs` (3600 lines) into 12 focused modules under `flowchart/` directory: `types.rs`, `parser.rs`, `layout/` (config, graph, subgraph, sugiyama), `render/` (colors, nodes, edges, subgraphs), `utils.rs`. Zero behavior changes, all 83 tests pass.

#### Single-Instance Performance
- **Instant file opening from Explorer** - Redesigned single-instance IPC for near-zero latency. Moved instance check to before config/icon loading so the secondary process exits in <100ms (was 3-5s). Replaced per-frame non-blocking poll with a dedicated background accept thread that wakes the UI immediately via `ctx.request_repaint()`, eliminating idle repaint delays (was up to 500ms). Added explicit `shutdown(Write)` for immediate EOF delivery. End-to-end: <50ms (was 3-10s).

#### View Mode
- **View mode bar always visible** - The view mode segmented control (Raw/Split/Rendered) now appears for all editor tabs, not just markdown/structured/tabular files. File types that don't support split view (e.g. `.rs`, `.py`, `.txt`) show a compact two-mode segment (Raw | Rendered). When default view mode is Split and a non-split-capable file is opened, the tab automatically falls back to Raw mode.

#### Window Controls
- **Window control button redesign** - Close (×), Minimize (–), Maximize/Restore, and Fullscreen buttons are now drawn with crisp manually-painted icons (line segments, no font glyphs), rounded hover backgrounds (4 px radius), and a more compact footprint (36 × 22 px, down from 46 × 28 px). All four buttons now have consistent rounded-rect hover styling.
- **Close button** - Icon drawn as two diagonal line segments for pixel-accurate rendering; switches to white on red hover.
- **Maximize button** - Rectangle icon with a thicker top edge (2 px) to suggest a window title bar; restore icon unchanged.
- **Fullscreen button** - Replaced broken arrow icon (was rendering as ×) with proper corner-bracket icons: expand ⌜⌝⌞⌟ when windowed, compress when in fullscreen.
- **NE corner resize re-enabled** - Top-right corner (`NorthEast` direction) can now be used to resize the window. The 12 px right margin on the button group keeps the 10 px corner grab zone button-free, so resize and close never conflict. `TITLE_BAR_BUTTON_RIGHT_MARGIN` constant documents the invariant.

### Fixed

- **Linux file dialog error handling** ([#97](https://github.com/OlaProeis/Ferrite/issues/97)) - Detect xdg-desktop-portal failures on Linux (Hyprland, Sway, i3, etc.) and show helpful error modal with distro-specific install instructions (pacman, apt, dnf) and "Copy Install Command" button, instead of silent failure
- **macOS Release .app Bundle** ([#93](https://github.com/OlaProeis/Ferrite/issues/93)) - Release CI now packages proper `.app` bundle via `cargo-bundle` instead of raw binary, fixing Gatekeeper blocking on macOS
- **Task List Checkbox Rendering** ([#95](https://github.com/OlaProeis/Ferrite/issues/95)) - Task list checkboxes now render as proper UI elements instead of ASCII `[ ]`/`[x]` in rendered view; bullet point markers suppressed for task list items
- **Light mode text invisible** - All `RichText::strong()` labels (section headers in Settings, Terminal, Files, About, and other panels) were invisible in light mode. Root cause: egui's `strong_text_color()` returns `widgets.active.fg_stroke.color`, which was set to `Color32::WHITE` for the pressed-button state. This bypasses `override_text_color`, rendering white-on-white text. Fixed by setting `active.fg_stroke` to `colors.text.primary` in the light theme.
- **Images not displaying in rendered mode** - Markdown `![](path)` images now render in Rendered/Split view; path resolution relative to document and workspace root; PNG, JPEG, GIF, WebP support; graceful placeholders for missing/unsupported files
- **CJK rendering after restart with explicit preference** ([#76](https://github.com/OlaProeis/Ferrite/issues/76)) - Preload user's preferred CJK font at startup when preference is explicit (non-Auto), so restored tabs render correctly without tofu. Verified: `preload_explicit_cjk_font()` loads the appropriate font, `bump_font_generation()` increments counter, `editor.rs` invalidates line cache (Task 45)
- **CJK fonts load on language switch** - Switching to Chinese or Japanese in the Welcome panel (or Settings) now lazily loads the required CJK font immediately, so translated UI labels render correctly instead of showing squares
- **Latin-only names in Language and CJK selectors** - Language and CJK Regional Preference dropdowns now use Latin-only display names (e.g. "Chinese (Simplified)", "Japanese") so they render correctly before CJK fonts load
- **Syntax highlighting per-frame re-parsing** - `highlight_line()` was called every frame before cache check, causing lag on long lines; now checks cache first and only parses on cache miss
- **Scrollbar position with word wrap** - Scrollbar thumb position now uses cumulative y-offsets from height cache instead of uniform line height; scrollbar accurately reflects position
- **Scrollbar drag reverse mapping** - Dragging scrollbar now uses `y_offset_to_line()` binary search instead of uniform division for accurate jumps
- **Scrollbar jumping** - Replaced per-frame `rebuild_height_cache` with dirty-flag approach; smoothed scrollbar height to avoid abrupt changes as wrap info is discovered
- **Crash on large selection delete with word wrap** - Fixed capacity overflow panic when deleting large selections; added `saturating_sub`, viewport clamping, and `truncate_wrap_info()` for stale entries
- **List item text not wrapping in preview** ([#82](https://github.com/OlaProeis/Ferrite/issues/82)) - Long list item text in rendered/split view extended as a single line beyond the pane edge instead of wrapping. Root cause: all 4 list item `TextEdit` widgets used `singleline` mode which fundamentally cannot wrap. Changed to `multiline` with custom `LayoutJob` layouter (matching the paragraph wrapping pattern), `desired_rows(1)`, and newline stripping to prevent Enter from inserting line breaks within a list item.
- **Empty list item causes heading mis-render** ([#82](https://github.com/OlaProeis/Ferrite/issues/82)) - Typing `- ` (dash-space, no content yet) after a paragraph caused the paragraph above to render as a large heading. Root cause: comrak interprets a single `-` followed by optional whitespace as a setext heading underline (valid per CommonMark spec), but in a markdown editor this is almost always the start of a list item. Added `fix_false_setext_headings()` post-processing in `parser.rs` that detects single-dash setext headings and converts them back to Paragraph + List(Item).
- **Windows IME backspace deleting editor text** ([#91](https://github.com/OlaProeis/Ferrite/issues/91)) - When using Chinese (or Japanese/Korean) input methods on Windows, pressing Backspace during IME composition deleted already-committed characters in the editor instead of only modifying the pinyin/romaji in the composition window. Root cause: egui forwards raw `Key::Backspace` events alongside IME preedit updates, and the editor processed both. Fixed by suppressing all `Key` and `Text` events while `ime_enabled` is true (active composition session). Affects Microsoft Pinyin, Xiaolanghao/Rime, and all other IME input methods on all platforms.
- **Crash when opening binary files as text** - Opening image files (PNG, JPEG, etc.) or other binary data as text documents caused a panic: "byte index is not a char boundary". Root cause: (1) Binary files were not detected before opening, (2) The `count_links()` and `count_images()` functions in `stats.rs` used unsafe byte string slicing that panicked on invalid UTF-8 boundaries. Fixed with: (1) New `is_binary_content()` function in `state.rs` that detects binary data using null byte detection and non-printable character ratio heuristics, (2) Safe string slicing using `get()` instead of direct byte indexing in `editor/stats.rs`. Binary files now show a user-friendly error message instead of crashing.
- **Extra spaces when copying from rendered mode** - Copying text from syntax-highlighted code blocks or inline-formatted paragraphs in rendered/split view inserted phantom spaces at every token boundary (e.g. `json. loads( f. read())` instead of `json.loads(f.read())`). Root cause: each syntax-highlighted segment and inline node was rendered as a separate `ui.label()`, and egui's default `item_spacing.x` (~8px) added gaps between them. Fixed by setting `item_spacing.x = 0.0` in code block horizontal layouts (`widgets.rs`) and inline content `horizontal_wrapped` layouts (`editor.rs`).
- **Session recovery dialog after "Don't Save"** - Closing the app with unsaved changes and choosing "Don't Save" caused the session recovery dialog to appear on next launch, also closing any active workspace. Root cause: `create_lock_file()` was called before `load_session_state()` at startup, so `check_and_clear_lock_file()` always found the just-created lock file and set `is_crash = true` on every launch. Combined with the session file recording `has_unsaved_content = true` for discarded tabs, this falsely triggered the recovery prompt. Also meant crash detection was completely broken (lock file never persisted through runtime). Fixed by reordering: load session state first (checks previous run's lock file), then create lock file for the current session.

---

## [0.2.6.1] - 2026-02-06

> **Patch release:** First code-signed release. Integrated terminal workspace, productivity hub, major app.rs refactoring into ~15 modules, and numerous bug fixes.

### Added

#### Integrated Terminal Workspace 🎉
> Contributed by [@wolverin0](https://github.com/wolverin0) in [PR #74](https://github.com/OlaProeis/Ferrite/pull/74) — first major community contribution!

- **Multiple terminal instances** - Create and manage multiple terminal sessions with tabs and shell selection (PowerShell, CMD, WSL, bash)
- **Tiling & splitting** - Create complex 2D grids with horizontal and vertical splits
- **Smart maximize** - Temporarily maximize any pane to focus on work (Ctrl+Shift+M)
- **Layout persistence** - Save and load your favorite terminal arrangements to JSON files
- **Theming & transparency** - Custom color schemes (Dracula, etc.) and background opacity
- **Drag-and-drop tabs** - Reorder terminals with visual feedback
- **AI-ready indicator** - Visual "breathing" animation when terminal is waiting for input (perfect for AI agents)

#### Productivity Hub
> Also contributed by [@wolverin0](https://github.com/wolverin0) in [PR #74](https://github.com/OlaProeis/Ferrite/pull/74)

- **Productivity panel** - Quick-access panel for common editing, navigation, and workflow tasks

#### Editor Improvements
- **Tab drag reorder** - Tabs can now be reordered by dragging with visual drop target indicator and `swap_tabs()` state method
- **File watcher auto-reload** - Externally modified files are now automatically reloaded when the tab has no unsaved changes; shows toast notification. If tab has unsaved changes, shows a warning instead
- **Undo after text formatting** - Bold, italic, and other formatting operations now create discrete undo entries via `break_group()` calls; Ctrl+Z reliably reverses only the format
- **Multiline blockquote rendering** - Consecutive blockquotes separated by blank lines are now merged into a single continuous block with one border
- **CJK first-line paragraph indentation** ([#20](https://github.com/OlaProeis/Ferrite/issues/20), [#26](https://github.com/OlaProeis/Ferrite/issues/26)) - Fixed first-line-only indentation for Chinese (2em) and Japanese (1em) paragraphs in rendered mode using egui `LayoutJob` with `leading_space`

#### Security
- **Code signing** - Windows artifacts (exe, MSI, portable zip) are now digitally signed via [SignPath.io](https://signpath.io/) with a production certificate from [SignPath Foundation](https://signpath.org). No more "Unknown publisher" warnings from Windows SmartScreen.

#### Memory Optimization
- **Memory diagnostics** - Added `[MEM]` log messages at startup showing memory usage at key initialization points (visible with `--log-level info`)

### Changed

#### App.rs Refactoring
> **Major restructure:** Split the monolithic 7,600+ line `app.rs` into ~15 focused modules under `src/app/`.

- New modules: `mod.rs`, `title_bar.rs`, `central_panel.rs`, `keyboard.rs`, `input_handling.rs`, `line_ops.rs`, `file_ops.rs`, `formatting.rs`, `navigation.rs`, `find_replace.rs`, `export.rs`, `dialogs.rs`, `status_bar.rs`, `helpers.rs`, `types.rs`
- See [refactoring plan](docs/technical/planning/app-rs-refactoring-plan.md)

### Fixed

#### Bug Fixes
- **Duplicate Line (Ctrl+Shift+D) wrong position** - Rewrote `handle_duplicate_line()` to use `cursor_position` (line, col) synced from FerriteEditor instead of stale `tab.cursors` char index
- **Keyboard shortcut conflict: Ctrl+Shift+E** ([#46](https://github.com/OlaProeis/Ferrite/issues/46)) - `ToggleFileTree` and `ExportHtml` were both bound to `Ctrl+Shift+E`. Changed `ExportHtml` to `Ctrl+Shift+X`
- **Maximize/restore button icon** - Button icon disappeared on hover because text was painted under the hover background. Rewrote to use custom painter drawing
- **Drag-drop image inserts at wrong position** - Image markdown link was inserted at stale `tab.cursors` position instead of actual editor cursor. Now uses `cursor_position` (line, col)
- **Smart paste not working** - Selection state was read from stale `tab.cursors` instead of FerriteEditor. Now queries FerriteEditor directly via `get_ferrite_editor_mut()`
- **Auto-save toggle inconsistency** - Title bar toggle directly flipped `auto_save_enabled` field instead of calling `toggle_auto_save()` which also clears `last_edit_time`
- **Rendered mode raw editor stuttering** - Switching from Rendered to Raw mode caused full FerriteEditor recreation, losing viewport/syntax state. Added `set_content()` method for in-place buffer replacement
- **Keyboard shortcut conflict: Ctrl+Backtick** - `FormatInlineCode` and `ToggleTerminal` both bound to same key. Changed `FormatInlineCode` to `Ctrl+Shift+Backtick`
- **CJK font crash on startup** ([#63](https://github.com/OlaProeis/Ferrite/issues/63)) - Fixed crash when a non-Auto CJK preference is persisted but the font cannot be loaded. Fonts now return `None` gracefully. Minor: tofu (□) may appear in settings labels when no CJK documents are open (fonts load lazily)
- **Portable Windows startup crash** ([#57](https://github.com/OlaProeis/Ferrite/issues/57)) - Validate persisted window position values on load. Corrupted values (NaN, infinity, out-of-bounds) are reset so the OS selects a safe default. Portable ZIP now always includes the `portable/` folder

#### Memory Optimization - CJK Font Loading
> **Reduced startup memory by ~80MB** for users with CJK font preferences set.

- **Lazy CJK font loading** - CJK fonts now load on-demand when text containing those scripts is detected, instead of loading all 4 fonts (~80MB) at startup
- **System locale detection** - Automatically detects system language and preloads only the ONE CJK font the user likely needs (~20MB):
  - Japanese locale (ja-JP) → Japanese font only
  - Korean locale (ko-KR) → Korean font only
  - Chinese Simplified (zh-CN) → SC font only
  - Chinese Traditional (zh-TW) → TC font only
  - Other locales → no preload (fully lazy)
- **Settings change optimization** - Changing CJK preference in settings no longer loads all fonts; only already-loaded fonts are preserved

**Memory impact:**
| Scenario | Before | After |
|----------|--------|-------|
| English user, no CJK | ~130 MB | ~50 MB |
| Japanese user | ~130 MB | ~70 MB |
| User with explicit CJK pref | ~130 MB | ~50 MB (loads on-demand) |

---

## [0.2.6] - 2026-01-26

> **Major Release:** Complete custom text editor (FerriteEditor) replacing egui's TextEdit, so 100MB+ files can be edited. This note originally said an 80MB file used ~80MB RAM. That figure was wrong for this release: Raw view kept the text more than once (measured ~370MB working set for an 82MB file in November 2026). The reduction is in [Unreleased](#unreleased). egui TextEdit used 460MB+ on a file of that size.

### Added

#### Custom Text Editor (FerriteEditor) 🎉
> **Milestone achieved:** Virtual scrolling replaced full-document galleys, so large files stay editable (egui TextEdit used 460MB+ for an 80MB file). The "~80MB RAM" wording this note used to carry was incorrect.

Complete ground-up reimplementation of the text editor:

- **FerriteEditor widget** - Custom text editor built with egui drawing primitives
- **Virtual scrolling** - Only renders visible lines + buffer, enabling 100MB+ file editing
- **Rope-based buffer** - O(log n) text operations via `ropey` crate for instant edits
- **Full selection support** - Click-drag, Shift+Arrow, Shift+Home/End, double-click (word), triple-click (line), Ctrl+A
- **Clipboard operations** - Ctrl+A/C/X/V with proper selection handling
- **Syntax highlighting** - Viewport-aware per-line highlighting using syntect
- **Search highlights** - Find/replace integration with capped highlight count (1000 max visible)
- **Bracket matching** - Windowed O(window) algorithm (~200 lines around cursor), works at any file size
- **Word wrap** - Dynamic line heights with proper visual cursor navigation
- **Undo/redo** - Operation-based EditHistory on each tab, Ctrl+Z/Ctrl+Y *(v0.3.0+: per-record grouping; v0.2.x used 500 ms merge)*
- **IME support** - Chinese Pinyin, Japanese Romaji, Korean Hangul input
- **Code folding** - Fold regions with gutter indicators, navigation skips folds
- **Multi-cursor** - Ctrl+Click to add cursors, simultaneous editing

#### UI/UX Improvements
- **Document navigation buttons** - Top/Middle/Bottom jump buttons in editor corner
- **Semi-transparent selection** - Selected text remains readable through highlight
- **Cursor blink** - Standard ~500ms blink interval with theme-aware color
- **Auto-focus new documents** - Cursor ready to type immediately without clicking
- **.txt files in Open dialog** - Text files now visible in default filter

### Fixed

#### Memory & Performance ([#45](https://github.com/OlaProeis/Ferrite/issues/45))
> **Critical fix:** Opening a 4MB text file caused 1.8GB RAM usage and laggy editor

- **Editor per-frame content clone** - Fixed 240MB/second allocation from cloning document every frame. Now uses lazy undo snapshot pattern.
- **Case-insensitive search allocation** - Fixed full document copy for search. Now uses regex `(?i)` flag for streaming search.
- **Search debouncing** - Added 150ms debounce preventing search on every keystroke.
- **Large file memory optimization** - Files >1MB get hash-based modification detection, cleared original bytes, reduced undo stack (10 vs 100).
- **Bracket matching O(N) fix** - Was allocating entire buffer every frame (4.8GB/sec for 80MB file). Now uses windowed ~20KB extraction.
- **Memory release on tab close** - Memory properly freed when closing large file tabs.

#### Editor Bugs
- **Text jumping to next line** - Fixed cursor unexpectedly jumping when typing at end of line
- **Cannot scroll to bottom** - Fixed missing lines at bottom of large files with/without word wrap
- **Outline/Minimap cursor placement** - Fixed cursor landing several lines below clicked heading
- **Search highlight alignment** - Fixed highlight drift on wrapped lines in large files
- **Box drawing characters** - Fixed U+2500-U+257F rendering as squares (added JetBrains Mono fallback)

#### UI Fixes
- **File browser context menu icons** - Fixed doubled/square icons in right-click menu
- **Link hover gear icon removed** - Click now edits, Ctrl+Click opens in browser
- **Initial cursor visibility** - New documents show blinking cursor immediately
- **Cursor appearance** - Theme-aware color, proper height matching line height
- **Windows Start Menu icon** - Fixed pixelated/low-res icon (proper multi-size .ico)

### Changed

#### FerriteEditor Modular Architecture
> Improved maintainability by splitting 2735-line monolith into focused modules

- **editor.rs refactored** - Reduced from 2735 to 1551 lines (43% reduction)
- **New modules extracted:**
  - `buffer.rs` - Rope-based TextBuffer with efficient text operations
  - `cursor.rs` - Cursor and Selection types with multi-cursor support
  - `history.rs` - EditHistory with operation-based undo/redo
  - `view.rs` - ViewState for virtual scrolling and viewport tracking
  - `line_cache.rs` - LRU galley cache for efficient rendering
  - `selection.rs` - Selection rendering, word boundaries, select_all
  - `highlights.rs` - Search/bracket highlight rendering
  - `find_replace.rs` - Replace operations with undo support
  - `mouse.rs` - Click position to cursor conversion
  - `search.rs` - Search match management API
  - `input/` - Keyboard and IME input handling
  - `rendering/` - Cursor, gutter, and text rendering
- **Pattern:** Rust's `impl FerriteEditor` distributed across modules

#### Integration Updates
- Format toolbar connected to FerriteEditor buffer operations
- Outline panel and minimap integrated with new scroll system
- Font settings dynamically update editor rendering
- Line numbers toggle works without restart
- File save preserves encoding through FerriteEditor

### Deferred to v0.2.7
- **Editor-Preview scroll synchronization** — **Addressed in v0.3.0** (split live sync + mode-toggle hybrid). See [`docs/technical/sync-scrolling.md`](docs/technical/sync-scrolling.md). Optional follow-ups: soft follow during scroll, mapping warmup for heavy Mermaid.
- **Large file preview disablement** - Preview disabled message for >5MB files
- **SignPath code signing** - Awaiting organization approval

### Technical
- Added `ropey` crate for rope-based text buffer
- New `src/editor/ferrite/` module structure with 15+ submodules
- `LARGE_FILE_THRESHOLD` (1MB) and `LARGE_FILE_MAX_UNDO` (10) constants
- Hash-based modification detection for large files
- Lazy undo snapshot pattern with `pending_undo_state`
- Search debounce with `find_search_pending` and `find_search_requested_at`
- ViewState tracks wrapped line heights for proper scrolling
- LineCache with LRU eviction (200 entries max)

## [0.2.5.3] - 2026-01-24

### Added

#### Flathub Distribution
- **Flathub submission files** - Added `.desktop` and `.metainfo.xml` files for Flathub packaging at `assets/linux/`

#### Code Signing (Pending)
- **SignPath integration** - Windows artifacts (exe, MSI, portable zip) will be code signed via [SignPath.io](https://signpath.io/) free tier for open source once organization approval is complete. This helps prevent Windows Defender false positives and establishes trust with users.
- **CI/CD signing workflow** - Signing is integrated into GitHub Actions release workflow and will run automatically on tagged releases once approved.

#### UI Improvements
- **View Mode Segmented Control** - Replaced single-letter toggle button (R/S/V) with a polished pill-shaped segmented control showing all three view modes at once. Users can now click directly on the mode they want (Raw, Split, Rendered) with clear visual feedback for the active mode. The control adapts to file type: 3 modes for markdown/CSV, 2 modes for JSON/YAML/TOML. Visible in both normal and Zen mode.
- **App logo in title bar** - Added Ferrite logo with transparent background to the title bar for better brand visibility.

#### Syntax Highlighting
- **Extended syntax support** - Added 100+ additional language syntaxes via `two-face` crate, including PowerShell (.ps1/.psm1/.psd1), TypeScript/TSX, Zig, Svelte, Vue, Terraform, Nix, and many more. Previously unsupported languages now get proper syntax highlighting instead of plain text.
- **Syntax theme selector** - New dropdown in Appearance settings to choose from 25+ syntax highlighting color themes including Dracula, Nord, Catppuccin (Mocha/Latte/Frappe/Macchiato), Gruvbox (light/dark), Solarized (light/dark), One Half, GitHub, VS Code Dark+, and more. Set to "Auto" to match the app theme.

### Fixed

#### Linux Desktop Integration
- **Alt-tab/taskbar visibility on Wayland** - Fixed Ferrite window not appearing in alt-tab switcher or taskbar on Linux desktop environments (KDE Plasma, GNOME) running Wayland. Added `app_id` to ViewportBuilder for proper window identification.

#### Icon Rendering
- **Find/Replace replace icon** - Fixed the replace icon (↳) showing as a square box in the Find and Replace panel. Changed to a universally-supported arrow character (→).
- **Tree viewer context menu icon** - Fixed the context menu button (⋯) in JSON/YAML/TOML tree viewer showing as a square. Changed to simple dots (...) for reliable rendering.
- **Font atlas pre-warming** - Added additional symbols (⇄⇅↳↵…⋯) to the font atlas pre-warm list to ensure they render correctly from startup.

#### UI Positioning
- **Recent files menu position** - Fixed the recent files/folders popup menu appearing below and covering the filename button in the status bar. Menu now appears above the button using proper anchor positioning.

#### Performance
- **Linux folder opening freeze** - Fixed critical 10+ second UI freeze when opening workspace folders on Linux (especially Fedora/KDE Plasma). Root causes:
  - **notify crate misconfiguration** - Was configured with `default-features = false, features = ["macos_kqueue"]` which disabled the inotify backend on Linux, forcing fallback to slow polling-based file watching that had to walk and stat entire directory trees.
  - **Synchronous recursive directory scanning** - `Workspace::new()` scanned the entire directory tree recursively on the main UI thread before showing anything. Now uses lazy loading: only the root directory is scanned initially, subdirectories are scanned on-demand when expanded.

#### Bug Fixes
- **Line breaks in list items** ([#41](https://github.com/OlaProeis/Ferrite/issues/41)) - Fixed hard line breaks (`\` at end of line) within list items showing as a square box instead of rendering as a proper line break.
- **Git deleted file icon rendering** - Fixed git "deleted" status icon showing as a square box in the file tree. The previous icon character (✕) was not supported by the embedded Inter font. Changed to standard ASCII minus character (-) for reliable cross-platform rendering.
- **Blockquote/table overflow** - Added horizontal scrolling for tables and blockquotes when content exceeds container width. Previously, wide content would expand the layout and break max line width for all subsequent content. Now wide tables scroll horizontally while the rest of the document respects the configured line width setting. Code blocks and mermaid diagrams already have internal horizontal scroll handling.
- **PowerShell file rendering collapse** - Fixed critical bug where PowerShell and other files without syntax definitions would collapse all content to a single line after initial render. Root cause: the fallback path for unsupported languages used `code.lines()` which strips newline characters. Fix uses `LinesWithEndings` to preserve newlines in plain text rendering.
- **View mode segment not clickable** - Fixed issue on Linux where clicking the view mode segment (R/S/V buttons) in the title bar would initiate window drag instead of switching modes. Increased the drag exclusion zone width to fully cover all title bar controls.
- **Inter font missing box-drawing characters** - Fixed box-drawing characters (─│┌┐└┘ etc.) rendering as squares when using Inter font. The embedded Inter font doesn't include Unicode box-drawing block (U+2500-U+257F). Added JetBrains Mono as fallback font for Inter to provide these characters.

## [0.2.5.2] - 2026-01-20

### Added

#### New Features
- **Delete Line shortcut** ([#29](https://github.com/OlaProeis/Ferrite/pull/29)) - Cmd/Ctrl+D deletes current line (configurable in settings) - thanks [@abcd-ca](https://github.com/abcd-ca)!
- **Move Line Up/Down** ([#29](https://github.com/OlaProeis/Ferrite/pull/29)) - Alt+Up/Down swaps current line with adjacent line - thanks [@abcd-ca](https://github.com/abcd-ca)!
- **macOS file type associations** ([#30](https://github.com/OlaProeis/Ferrite/pull/30)) - Ferrite appears in Finder's "Open With" menu for .md, .json, .yaml, .toml, .txt files - thanks [@abcd-ca](https://github.com/abcd-ca)!

#### Installation & Distribution
- **Windows portable build** - True portable mode (`ferrite-portable-windows-x64.zip`) with `portable` folder for self-contained operation. All settings stored next to executable - perfect for USB drives.
- **Windows MSI installer** - Proper Windows installer (`ferrite-windows-x64.msi`) with Start Menu shortcut, application icon, and clean uninstall support via Windows Settings. Built with WiX Toolset.
- **Linux RPM package** - Native package (`ferrite-editor.x86_64.rpm`) for Fedora, RHEL, CentOS, Rocky Linux, and other RPM-based distributions. Includes desktop entry and icon integration.

#### Internationalization
- **I18n audit & cleanup** - Comprehensive audit of hardcoded strings, replacement with translation keys
- **Orphaned key removal** - Removed ~200 unused translation keys from locale files
- **Locale file sync** - All locale files now have consistent structure matching en.yaml
- **New language support** - Added Estonian and Norwegian Bokmål via Weblate community translations

### Fixed

#### Bug Fixes
- **Ctrl+X cutting entire document** - Fixed egui bug where Ctrl+X with no text selection would cut the entire document. Now correctly does nothing when nothing is selected.
- **Linux window drag stuck mouse** - Fixed critical bug where dragging the custom title bar on Linux caused the mouse to get "stuck" in drag mode. Root cause: egui's widget-level drag tracking desynchronized with the window manager after `ViewportCommand::StartDrag`. Fix bypasses egui's drag state machine entirely, using raw input detection (`primary_pressed()`) for immediate, reliable window drag initiation.
- **Split mode cursor position** ([#29](https://github.com/OlaProeis/Ferrite/pull/29)) - Line operations now work correctly in Split view; rendered pane no longer overwrites cursor position - thanks [@abcd-ca](https://github.com/abcd-ca)!
- **macOS modifier tooltips** ([#28](https://github.com/OlaProeis/Ferrite/pull/28), [#29](https://github.com/OlaProeis/Ferrite/pull/29)) - Tooltips now show "Cmd+E" on macOS instead of hardcoded "Ctrl+E" - thanks [@abcd-ca](https://github.com/abcd-ca)!
- **Semantic minimap highlight accuracy** - Use byte offsets matching search behavior for correct highlight positioning

> **Note:** Opening files via "Open With" or dragging onto app icon not yet supported on macOS due to [winit#1751](https://github.com/rust-windowing/winit/issues/1751). Workaround: use `open -a Ferrite file.md` or File > Open.

## [0.2.5.1] - 2026-01-17

### Added

#### Idle Mode CPU Optimization
- **Tiered idle repaint system** - Implements intelligent repaint scheduling based on user interaction time:
  - Active (animations/dialogs): Continuous repaint at 60 FPS
  - Light idle (0-2 seconds): 100ms interval (~10 FPS)
  - Deep idle (2+ seconds): 500ms interval (~2 FPS)
- **User interaction tracking** - Detects keyboard, mouse, and scroll activity to determine idle state
- **Scroll animation awareness** - Continuous repaint during sync scroll animations

#### Multi-Encoding File Support
- **Automatic encoding detection** - Files are now automatically detected for encoding on open using `encoding_rs` and `chardetng` crates. No more garbled text when opening legacy files.
- **Common encoding support** - Full support for Latin-1, Windows-1252, ISO-8859-x, Shift-JIS, EUC-KR, GBK, and other common encodings beyond UTF-8.
- **Status bar indicator** - Current file encoding displayed in status bar with click-to-change dropdown menu for manual encoding selection.
- **Preserve encoding on save** - Files are saved back in their original encoding by default, not forced to UTF-8.

#### Memory Optimization
- **CJK font lazy loading** - CJK fonts (Korean, Japanese, Chinese) are now loaded on-demand when CJK characters are detected in documents, rather than at startup. This reduces idle memory usage from ~250MB to ~72MB for non-CJK users.
- **Granular per-language CJK loading** - Each CJK language font is loaded independently based on detected script (Hangul → Korean font, Hiragana/Katakana → Japanese font, Han characters → user's preferred Chinese variant). Opening a Korean document only loads Korean fonts (~30MB), not all CJK fonts (~180MB).
- **Custom memory allocators** - Platform-specific high-performance allocators: `mimalloc` on Windows, `jemalloc` on Linux/macOS. Reduces heap fragmentation and memory usage, especially for long-running sessions.
- **Viewer state cleanup** - Fixed memory leak by cleaning up `tree_viewer_states`, `csv_viewer_states`, and `sync_scroll_states` HashMap entries when tabs are closed.
- **egui temp data cleanup** - Stale `SyntaxHighlightCache` and per-tab temporary data cleared from egui memory on tab close.

#### Cursor Positioning Improvements
- **Galley-based click mapping** - Use egui's Galley for accurate click-to-character index conversion in rendered/split view click-to-edit.
- **Formatting marker mapping** - Map displayed text positions to raw markdown positions accounting for `**`, `*`, `` ` ``, `~~`, and `[links](url)` syntax.
- **Text wrapping support** - Handle wrapped lines correctly by using actual text rect width for measurement.
- **Bold font measurement** - Use bold font for measurement when content starts with bold markers for better accuracy.

#### Scroll Navigation Accuracy
- **Unified scroll calculation** - Single function for all scroll-to-line operations (find, search-in-files, outline, minimap) ensuring consistent positioning.
- **Fixed off-by-one errors** - Consistent 0-indexed vs 1-indexed line number handling across all navigation functions.
- **Fresh line height** - Ensure actual rendered line height is used instead of stale/default values when calculating scroll positions.
- **Large file accuracy** - Scroll navigation now works correctly in files with 3000+ lines; previously target lines could be hundreds of pixels off or completely out of view.
- **Semantic minimap highlight fix** - Fixed highlight offset when clicking items in semantic minimap/outline panel. The highlight now correctly marks the target line by using byte offsets (matching search behavior) instead of character offsets.

#### Settings & UX
- **Session restore option** - New setting to disable tab restoration on startup. When disabled, app starts with a single empty tab instead of restoring previous session.

### Fixed

#### CPU Usage Optimization
- **Fixed 10% idle CPU usage** - Application now uses <1% CPU when truly idle (previously ~10% even with no user interaction)
- **Window title optimization** - Only send viewport title command when title actually changes, avoiding per-frame overhead
- **Disabled repaint on widget change** - Set `options.repaint_on_widget_change = false` to prevent unnecessary repaints
- **Animation time optimization** - Removed conflicting animation_time override in ThemeManager

#### Intel Mac CPU Usage ([#24](https://github.com/OlaProeis/Ferrite/issues/24))
- **Removed verbose debug logging** - Eliminated `[LIST_ITEM_DEBUG]` statements in rendered mode that generated ~50,000 log lines per 22 seconds.
- **Fixed continuous repaint in Rendered mode** - Root cause: `Sense::hover()` on scroll area content caused ~60fps repaints bypassing idle throttling. Changed to `Sense::focusable_noninteractive()` for proper ~10fps idle throttling.

#### Bug Fixes
- **New file dirty flag** - New untitled files no longer prompt to save when closed if they haven't been modified.
- **CJK first-line indentation** - Paragraph indentation now correctly applies only to the first line, not the entire paragraph.
- **Workspace close button alignment** - X button to close workspace panel shifted left to prevent overlap with resize handles.
- **Linux close button** - Fixed issue where window close button couldn't be clicked due to hit-testing/overlay interference.

### Technical
- New `last_interaction_time` field tracks user activity for idle detection
- New `get_idle_repaint_interval()` returns appropriate interval based on idle duration
- New `had_user_input()` detects keyboard, mouse, and scroll events
- Enhanced `needs_continuous_repaint()` to check for scroll animations
- Explicit vsync and run_and_return settings in NativeOptions
- Added FPS diagnostic logging (debug builds only) for idle CPU optimization verification
- New `CjkScriptDetection` struct and `detect_cjk_scripts()` function for granular script identification
- Per-language `AtomicBool` flags track which CJK fonts have been loaded
- `CjkLoadSpec` determines fonts to load based on detected scripts and user preferences
- Platform-conditional allocator setup in `main.rs` with feature flags
- Documentation: [Idle Mode Optimization](docs/technical/platform/idle-mode-optimization.md)

### Changed

#### Antivirus False Positive Mitigation
- **Adjusted release build profile** - Changed `lto` from "fat" to "thin", `opt-level` from "z" to "3", disabled symbol stripping to reduce Windows Defender false positives.
- **Documentation** - Added "Antivirus False Positives" section to README explaining the issue and workarounds.

## [0.2.5] - 2026-01-16

### Added

#### Mermaid Improvements
- **Modular refactor** - Split 7000+ line `mermaid.rs` into `src/markdown/mermaid/` directory with separate files per diagram type
- **Edge parsing fixes** - Fix chained edge parsing (`A --> B --> C`), arrow pattern matching, label extraction
- **Flowchart direction fix** - Respect LR/TB/RL/BT direction keywords in layout algorithm
- **Node detection fixes** - Fix missing nodes and improve branching layout in complex flowcharts
- **YAML frontmatter support** - Parse `---` metadata blocks with `title:`, `config:` etc. (MermaidJS v8.13+ syntax)
- **Parallel edge operator** - Support `A --> B & C & D` syntax for multiple edges from one source
- **Rendering performance** - AST and layout caching with blake3 hashing for complex diagrams
- **classDef/class styling** - Node styling via `classDef` and `class` directives
- **linkStyle edge styling** - Edge customization via `linkStyle` directive
- **Subgraph improvements** - Layer clustering, internal layout, edge routing, title expansion, nested margins
- **Asymmetric shape rendering** - Flag/asymmetric node shape with proper text centering
- **Viewport clipping fix** - Prevent diagram clipping with negative coordinate shifting
- **Crash prevention** - Infinite loop safety, panic handling for malformed input

#### Split View Enhancements
- **Dual editable panes** - Split view rendered pane is now fully editable, matching full Rendered mode behavior
- Both panes edit the same content with changes syncing instantly
- Full undo/redo support for edits in either pane

#### Git Integration
- **Git status auto-refresh** - Automatic refresh of file tree git badges on file save, window focus, periodic interval (10 seconds), and file system events
- **Debounced refresh** - 500ms debounce prevents excessive git2 calls during rapid operations

#### CSV Support ([#19](https://github.com/OlaProeis/Ferrite/issues/19))
- **CSV/TSV viewer** - Native table view for CSV and TSV files with fixed-width column alignment
- **Rainbow column coloring** - Alternating column colors for improved readability
- **Delimiter detection** - Auto-detect comma, tab, semicolon, pipe separators
- **Header row detection** - Intelligent detection and highlighting of header rows

#### Internationalization ([#18](https://github.com/OlaProeis/Ferrite/issues/18))
- **i18n infrastructure** - YAML translation files in `locales/` directory with rust-i18n integration
- **Weblate integration** - Community translations via [hosted.weblate.org/projects/ferrite](https://hosted.weblate.org/projects/ferrite/)
- **String extraction** - UI strings moved to translation keys

#### CJK Writing Conventions ([#20](https://github.com/OlaProeis/Ferrite/issues/20))
- **Paragraph indentation** - First-line indentation setting for Chinese (2 chars), Japanese (1 char), or custom
- **Rendered view support** - Apply `text-indent` styling to paragraphs in preview mode

#### New Features
- **Keyboard shortcut customization** - Users can rebind shortcuts via settings panel; stored in config.json
- **Custom font selection** ([#15](https://github.com/OlaProeis/Ferrite/issues/15)) - Select preferred font for editor and UI; important for CJK regional glyph preferences
- **Main menu UI redesign** - Modernized main menu with improved layout and visual design
- **Windows fullscreen toggle** ([#15](https://github.com/OlaProeis/Ferrite/issues/15)) - Dedicated fullscreen button (F10) separate from Zen mode (F11)

#### Semantic Minimap
- **Header labels** - Display actual H1/H2/H3 text in minimap instead of unreadable scaled pixels
- **Content type indicators** - Visual markers for code blocks, mermaid diagrams, tables, images
- **Density visualization** - Text density shown as subtle horizontal bars between headers
- **Mode toggle** - Settings option to choose "Visual" (pixel) or "Semantic" (labels) mode

#### Editor Productivity
- **Drag & drop images** - Drop images into editor → auto-save to `./assets/` → insert markdown link
- **Table of Contents generation** - Insert/update `<!-- TOC -->` block with auto-generated heading links (Ctrl+Shift+U)
- **Document statistics panel** - Tabbed info panel with word count, reading time, heading/link/image counts
- **Snippets/abbreviations** - User-defined text expansions (`;date` → current date, `;time` → current time)
- **Recent folders** - Recent files menu now includes workspace folders

#### Branding
- **New Ferrite logo** - Orange geometric crystal icon
- **Platform icons** - Windows `.ico`, macOS `.iconset`, Linux PNGs (16-512px)
- **Window icon** - Embedded 256px icon replaces default eframe "E" logo

### Fixed

#### Bug Fixes
- **Search highlight drift** - Fixed find/search highlight boxes drifting progressively further from matched text; caused by byte vs character position mismatch in UTF-8 text
- **Config.json persistence** ([#15](https://github.com/OlaProeis/Ferrite/issues/15)) - Fixed window state dirty flag; settings now persist correctly across restarts
- **Session restore reliability** - Workspace folders and recent files now persist correctly across restarts with atomic file writes
- **Recent files persistence** - Recent files list now saves immediately on file open, pruning stale paths
- **Line width in rendered/split view** ([#15](https://github.com/OlaProeis/Ferrite/issues/15)) - Line width setting now respects pane boundaries with proper centering behavior
- **Quick switcher mouse support** - Fixed mouse hover/click not working (item flickering but not selecting)
- **Table editing cursor loss** - Table cells no longer lose focus after each keystroke in Rendered/Split modes; edits are buffered and committed when focus leaves (deferred update model)
- **Zen mode rendered centering** - Content now centers properly in rendered/split view when Zen mode (F11) is active
- **Windows top edge resize** ([#15](https://github.com/OlaProeis/Ferrite/issues/15)) - Window can now be resized from all edges including top
- **macOS Intel CPU optimization** ([#24](https://github.com/OlaProeis/Ferrite/issues/24)) - Idle repaint scheduling reduces CPU usage on Intel Macs

### Technical
- Split `mermaid.rs` into modular structure: `src/markdown/mermaid/` with `mod.rs`, `flowchart.rs`, `sequence.rs`, etc.
- Added `GitAutoRefresh` struct for managing refresh timing and focus tracking
- Added `had_focus_last_frame` and `content_modified` fields to `TableEditState` for focus tracking
- Added blake3 hashing for Mermaid diagram caching
- Added 11 unit tests for git auto-refresh logic
- Added comprehensive technical documentation in `docs/technical/`

### Deferred
- **Mermaid diagram toolbar** ([#4](https://github.com/OlaProeis/Ferrite/issues/4)) - Toolbar button to insert mermaid code blocks (deferred to v0.3.0)
- **Mermaid syntax hints** ([#4](https://github.com/OlaProeis/Ferrite/issues/4)) - Help panel with diagram type syntax examples (deferred to v0.3.0)
- **Simplified Chinese translation** - Waiting for community contributor (deferred)
- **Mermaid code cleanup** - Flowchart.rs modular refactor and documentation (deferred to v0.2.6)
- **Executable code blocks** - Run code snippets in preview (deferred to v0.2.6)
- **Content blocks/callouts** - GitHub-style `[!NOTE]` admonitions (deferred to v0.2.6)

## [0.2.3] - 2025-01-12

### Added

#### Editor Productivity
- **Go to Line (Ctrl+G)** - Quick navigation to specific line number with modal dialog and viewport centering
- **Duplicate Line (Ctrl+Shift+D)** - Duplicate current line or selection with proper char-to-byte index handling
- **Move Line Up/Down (Alt+↑/↓)** - Rearrange lines without cut/paste, cursor follows moved line
- **Auto-close Brackets & Quotes** - Type `(`, `[`, `{`, `"`, or `'` to get matching pair with cursor in middle; selection wrapping and skip-over behavior
- **Smart Paste for Links** - Select text then paste URL to create `[text](url)` markdown link; image URLs create `![](url)` syntax

#### UX Improvements
- **Configurable line width** ([#15](https://github.com/OlaProeis/Ferrite/issues/15)) - Limit text width for improved readability with presets (Off/80/100/120) or custom value; text centered in viewport

#### Platform & Distribution
- **macOS Intel cross-compilation** - CI now cross-compiles for Intel Macs from ARM64 runner

### Fixed

#### Bug Fixes
- **Task list rendering** - Task list items with inline formatting now render correctly; fixed checkbox alignment and replaced interactive checkboxes with non-interactive ASCII-style `[ ]`/`[x]` markers (interactive editing planned for v0.3.0)
- **macOS Intel support** ([#16](https://github.com/OlaProeis/Ferrite/issues/16)) - Fixed artifact naming for Intel Mac builds; separate x86_64 build via `macos-13` runner
- **Linux close button cursor flicker** - Fixed cursor rapidly switching between pointer/resize near window close button by adding title bar exclusion zone (35px) for north-edge resize detection and cursor caching

### Technical
- Added 7 new technical documentation files in `docs/technical/`
- Extended keyboard shortcut system with pre-render key consumption for move line operations

## [0.2.2] - 2025-01-11

### Added

#### CLI Features
- **Command-line file opening** ([#9](https://github.com/OlaProeis/Ferrite/issues/9)) - Open files directly: `ferrite file.md`, `ferrite file1.md file2.md`, or `ferrite ./folder/`
- **Version and help flags** ([#10](https://github.com/OlaProeis/Ferrite/issues/10)) - Support for `-V/--version` and `-h/--help` CLI arguments
- **Configurable log level** ([#11](https://github.com/OlaProeis/Ferrite/issues/11)) - New `log_level` setting in config.json with CLI override (`--log-level debug|info|warn|error|off`)

#### UX Improvements
- **Default view mode setting** ([#3](https://github.com/OlaProeis/Ferrite/issues/3)) - Choose default view mode (Raw/Rendered/Split) for new tabs in Settings > Appearance

### Fixed

#### Bug Fixes
- **CJK character rendering** ([#7](https://github.com/OlaProeis/Ferrite/issues/7)) - Multi-region CJK support (Korean, Chinese, Japanese) via system font fallback (PR [#8](https://github.com/OlaProeis/Ferrite/pull/8) by [@SteelCrab](https://github.com/SteelCrab) 🙏)
- **Undo/redo behavior** ([#5](https://github.com/OlaProeis/Ferrite/issues/5)) - Fixed scroll position reset, focus loss, double-press requirement, and cursor restoration
- **UTF-8 tree viewer crash** - Fixed string slicing panic when displaying JSON/YAML with multi-byte characters (Norwegian øæå, Chinese, emoji)
- **Misleading code folding UI** ([#12](https://github.com/OlaProeis/Ferrite/issues/12)) - Fold indicators now hidden by default (setting available for power users); removed confusing "Raw View" button from tree viewer toolbar

#### Performance
- **Large file editing** - Deferred syntax highlighting keeps typing responsive in 5000+ line files
- **Scroll performance** - Galley caching for instant syntax colors when scrolling via minimap

### Changed
- **Ubuntu 22.04 compatibility** ([#6](https://github.com/OlaProeis/Ferrite/issues/6)) - Release builds now target Ubuntu 22.04 for glibc 2.35 compatibility

### Documentation
- Added CLI reference documentation (`docs/cli.md`)
- Added technical docs for log level config, default view mode, and code folding UI changes

## [0.2.1] - 2025-01-10

### Added

#### Mermaid Diagram Enhancements
- **Sequence Diagram Control Blocks** - Full support for `loop`, `alt`, `opt`, `par`, `critical`, `break` blocks with proper nesting and colored labels
- **Sequence Activation Boxes** - `activate`/`deactivate` commands and `+`/`-` shorthand on messages for lifeline activation tracking
- **Sequence Notes** - `Note left/right/over` syntax with dog-ear corner rendering
- **Flowchart Subgraphs** - Nested `subgraph`/`end` blocks with semi-transparent backgrounds and direction overrides
- **Composite/Nested States** - State diagrams now support `state Parent { ... }` syntax with recursive nesting
- **Advanced State Transitions** - Color-coded transitions, smart anchor points, and cross-nesting-level edge routing

#### Layout Improvements
- **Flowchart Branching** - Sugiyama-style layered graph layout with proper side-by-side branch placement
- **Cycle Detection** - Back-edges rendered with smooth bezier curves instead of crossing lines
- **Smart Edge Routing** - Decision node edges exit from different points to prevent crossing
- **Edge Declaration Order** - Branch ordering now matches Mermaid's convention (later-declared edges go left)

### Fixed
- **Text Measurement** - Replaced character-count estimation with egui font metrics for accurate node sizing
- **Node Overflow** - Nodes dynamically resize to fit their labels without clipping
- **Edge Labels** - Long labels truncate with ellipsis instead of overflowing
- **User Journey Icons** - Fixed unsupported emoji rendering with text fallbacks

### Technical
- Extended `mermaid.rs` from ~4000 to ~6000+ lines
- Added technical documentation for all new features in `docs/technical/`

## [0.2.0] - 2025-01-09

### Added

#### Major Features
- **Split View** - Side-by-side raw editor and rendered preview with resizable divider and per-tab split ratio persistence
- **MermaidJS Native Rendering** - 11 diagram types rendered natively in Rust/egui (flowchart, sequence, pie, state, mindmap, class, ER, git graph, gantt, timeline, user journey)
- **Editor Minimap** - VS Code-style scaled preview with click-to-navigate, viewport indicator, and search highlights visible in minimap
- **Code Folding** - Fold detection for headings, code blocks, and lists with gutter indicators (▶/▼) and indentation-based folding for JSON/YAML
- **Live Pipeline Panel** - Pipe JSON/YAML content through shell commands with real-time output preview and command history
- **Zen Mode** - Distraction-free writing with centered text column and configurable column width
- **Git Integration** - Visual status indicators in file tree showing modified, added, untracked, and ignored files (using git2 library)
- **Auto-Save** - Configurable delay (default 15s), per-tab toggle, temp-file based for safety
- **Session Persistence** - Restore open tabs on restart with cursor position, scroll offset, view mode, and per-tab split ratio
- **Bracket Matching** - Highlight matching brackets `()[]{}<>` and markdown emphasis pairs `**` and `__` with theme-aware colors

### Fixed
- **Rendered Mode List Editing** - Fixed item index mapping issues, proper structural key hashing, and edit state consistency (Tasks 64-69)
- **Light Mode Contrast** - Improved text and border visibility with WCAG AA compliant contrast ratios, added separator between tabs and editor
- **Scroll Synchronization** - Bidirectional sync between Raw and Rendered modes with hybrid line-based/percentage approach and mode switch scroll preservation
- **Search-in-Files Navigation** - Click result now scrolls to match with transient highlight that auto-clears on scroll or edit
- **Search Panel Viewport** - Fixed top and bottom clipping issues with proper bounds calculation

### Changed
- **Tab Context Menu** - Reorganized icons with logical grouping for better visual clarity

### Technical
- Added ~4000 lines of Mermaid rendering code in `src/markdown/mermaid.rs`
- New modules: `src/vcs/` for git integration, `src/editor/minimap.rs`, `src/editor/folding.rs`, `src/editor/matching.rs`, `src/ui/pipeline.rs`, `src/config/session.rs`
- Comprehensive technical documentation for all major features in `docs/technical/`

### Deferred
- **Multi-cursor editing** (Task 72) - Deferred to v0.3.0, requires custom text editor implementation

## [0.1.0] - 2025-01-XX

### Added

#### Core Editor
- Multi-tab file editing with unsaved changes tracking
- Three view modes: Raw, Rendered, and Split (Both)
- Full undo/redo support per tab (Ctrl+Z, Ctrl+Y)
- Line numbers with scroll synchronization
- Text statistics (words, characters, lines) in status bar

#### Markdown Support
- WYSIWYG markdown editing with live preview
- Click-to-edit formatting for lists, headings, and paragraphs
- Formatting toolbar (bold, italic, headings, lists, links, code)
- Sync scrolling between raw and rendered views
- Syntax highlighting for code blocks (syntect)
- GFM (GitHub Flavored Markdown) support via comrak

#### Multi-Format Support
- JSON file editing with tree viewer
- YAML file editing with tree viewer
- TOML file editing with tree viewer
- Tree viewer features: expand/collapse, inline editing, path copying
- File-type aware adaptive toolbar

#### Workspace Features
- Open folders as workspaces
- File tree sidebar with expand/collapse
- Quick file switcher (Ctrl+P) with fuzzy matching
- Search in files (Ctrl+Shift+F) with results panel
- File system watching for external changes
- Workspace settings persistence (.ferrite/ folder)

#### User Interface
- Modern ribbon-style toolbar
- Custom borderless window with title bar
- Custom resize handles for all edges and corners
- Light and dark themes with runtime switching
- Document outline panel for navigation
- Settings panel with appearance, editor, and file options
- About dialog with version info
- Help panel with keyboard shortcuts reference
- Native file dialogs (open, save, save as)
- Recent files menu in status bar
- Toast notifications for user feedback

#### Export Features
- Export document to HTML file with themed CSS
- Copy as HTML to clipboard

#### Platform Support
- Windows executable with embedded icon
- Linux .desktop file for application integration
- macOS support (untested)

#### Developer Experience
- Comprehensive technical documentation
- Optimized release profile (LTO, symbol stripping)
- Makefile for common build tasks
- Clean codebase with zero clippy warnings

### Technical Details
- Built with Rust 1.70+ and egui 0.28
- Immediate mode GUI architecture
- Per-tab state management
- Platform-specific configuration storage
- Graceful error handling with fallbacks

---

## Version History

- **0.3.1** - YouTube embeds, multi-window, Mermaid second wave, CSV cell editing, GitHub HTML subset, search-first Settings, spellcheck, preview lock, CRLF preservation, rendered arrow navigation, and the Linux QA close-out. See [0.3.1](#031---2026-11-11).
- **0.3.0** - eframe/egui 0.34.2, PDF and themed HTML export, executable code blocks, rendered edit session, split-view scroll sync, accent color, Mermaid first wave, Phosphor icons, session recovery, quick notes
- **0.2.8** - Command palette, LSP integration (Phases 1-2), HarfRust text shaping, image/PDF viewer tabs, rendered view performance (AST caching, viewport culling, lazy estimation), per-frame O(N) elimination, background file loading, strict line breaks, middle-click close tabs, custom font crash prevention, 13 bug fixes
- **0.2.7** - Wikilinks & backlinks, Vim mode, welcome view, GitHub-style callouts, check for updates, Ctrl+Scroll zoom, keep text selected after formatting, frontmatter editor, format toolbar & side panel toggles, lazy CSV parsing, large file detection, single-instance protocol, MSI installer overhaul, Nix/NixOS flake support, Unicode complex script font loading (Phase 1), Linux portal dialog error handling, macOS .app bundle CI, task list checkbox rendering, flowchart refactoring, window control redesign, word-wrap scroll fixes, 20+ bug fixes
- **0.2.6.1** - First signed release, integrated terminal workspace, productivity hub, app.rs refactoring (~15 modules), CJK memory optimization, 8+ bug fixes
- **0.2.6** - Custom text editor with virtual scrolling (critical for large files), memory optimization fixes
- **0.2.5.3** - Windows code signing (SignPath), View Mode Segmented Control, app logo in title bar, extended syntax highlighting (100+ languages), syntax theme selector (25+ themes), list line break fix, table overflow fix, PowerShell rendering fix
- **0.2.5.2** - Delete Line shortcut, Move Line Up/Down, macOS file associations, Windows portable build, MSI installer, Linux RPM package, Linux window drag fix, I18n cleanup, new language support
- **0.2.5.1** - Multi-encoding support, memory optimization (250MB → 60-80MB), CPU optimization (10% → <1% idle), cursor positioning improvements, Intel Mac CPU fix, bug fixes
- **0.2.5** - Mermaid refactor, CSV viewer, semantic minimap, i18n, CJK indentation, custom fonts, snippets, TOC generation, drag-drop images, document statistics, main menu redesign, split view editing, bug fixes
- **0.2.3** - Editor productivity release (Go to Line, Duplicate Line, Move Line, Auto-close, Smart Paste, Line Width)
- **0.2.2** - Stability & CLI release (CJK fonts, undo/redo fixes, CLI arguments, default view mode)
- **0.2.1** - Mermaid diagram improvements (control blocks, subgraphs, nested states, improved layout)
- **0.2.0** - Major feature release (Split View, Mermaid, Minimap, Git integration, and more)
- **0.1.0** - Initial public release

[Unreleased]: https://github.com/OlaProeis/Ferrite/compare/v0.3.1...0.3.2-experimental
[0.3.1]: https://github.com/OlaProeis/Ferrite/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/OlaProeis/Ferrite/compare/v0.2.9...v0.3.0
[0.2.9]: https://github.com/OlaProeis/Ferrite/compare/v0.2.8...v0.2.9
[0.2.8]: https://github.com/OlaProeis/Ferrite/compare/v0.2.7...v0.2.8
[0.2.7]: https://github.com/OlaProeis/Ferrite/compare/v0.2.6.1...v0.2.7
[0.2.6.1]: https://github.com/OlaProeis/Ferrite/compare/v0.2.6...v0.2.6.1
[0.2.6]: https://github.com/OlaProeis/Ferrite/compare/v0.2.5-hotfix.3...v0.2.6
[0.2.5.3]: https://github.com/OlaProeis/Ferrite/compare/v0.2.5-hotfix.2...v0.2.5-hotfix.3
[0.2.5.2]: https://github.com/OlaProeis/Ferrite/compare/v0.2.5-hotfix.1...v0.2.5-hotfix.2
[0.2.5.1]: https://github.com/OlaProeis/Ferrite/compare/v0.2.5...v0.2.5-hotfix.1
[0.2.5]: https://github.com/OlaProeis/Ferrite/compare/v0.2.3...v0.2.5
[0.2.3]: https://github.com/OlaProeis/Ferrite/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/OlaProeis/Ferrite/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/OlaProeis/Ferrite/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/OlaProeis/Ferrite/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/OlaProeis/Ferrite/releases/tag/v0.1.0
