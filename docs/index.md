# Documentation Index

> **Index rules:** This file is a documentation map only. Do not add project history, task lists, architecture overviews, or session notes. When adding docs, append a single bullet with a one-line description under the appropriate section.

## Core Context
- `ai-context.md` - Ferrite v0.3.1 — Leftover Bug Fix & Editor Closeout (PRD) agent rules, architecture, and where things live.

## Technical Docs
- `technical/config/atomic-config-save.md` — Atomic `config.json.tmp` save; `config.json.bak` is the previous file; failed full load does not overwrite `.bak` until `note_user_settings_edit`.
- `technical/config/settings-debounced-save.md` — SI-4 / ISS-74: Settings toggles flush to `config.json` after 500 ms debounce (`poll_settings_save_debounce`) or immediately when the Settings tab closes; round 3 anchors the debounce on the first unsaved change, uses one clock, and stops per-frame geometry dirtying.
- `technical/config/corrupt-config-rename.md` — Syntax-invalid `config.json` renamed to `config.json.corrupt-YYYYMMDD-HHMMSS` (keep 3); defaults loaded; `ConfigLoadOutcome::CorruptFileRenamed` and `AppState.corrupt_config_renamed_to`.
- `technical/config/tolerant-settings-load.md` — Per-field tolerant `config.json` load (ISS-9): `from_json_tolerant`, `TolerantSettingsLoad.dropped_field_count`, wired in `load_config_internal` after the file parses as JSON.
- `technical/config/config-load-toasts.md` — One-shot startup toasts for corrupt config rename and invalid-field recovery; `notification.config_*` locale keys; `show_pending_config_load_toasts` in `FerriteApp`.
- `technical/config/temp-data-dir-test-helper.md` — `with_temp_data_dir` isolates config/session tests; audit fails if a test calls `get_config_dir()` outside that helper.
- `technical/config/cli-parser.md` — `src/cli.rs` + `main::resolve_cli_from_args`: paths, `--log-level`, `--new-instance`, help/version exit 0, parse errors exit 2; no `clap`.
- `technical/config/stderr-logger.md` — `logging::init` in `main` (stderr, level/target/message, no `RUST_LOG`); effective level CLI → config → Warn; no `env_logger`.
- `technical/config/shipped-language-locales.md` — ISS-56: all 10 `locales/*.yaml` in `Language::all()`; ja/zh_Hans title-bar and keyboard command keys; `language_all_matches_locale_files` + extended `locale_keys_exist_in_all_yaml`.
- `technical/platform/macos-open-with.md` — macOS Finder Open With (#154); winit 0.30 openURLs inject + AE queue; cold/warm tab routing via `handle_macos_open_paths`; CLI escape hatch.
- `technical/platform/os-open-target.md` — `platform::open_that` launches a path or URL via `ShellExecuteW`, `xdg-open`, or `/usr/bin/open` and returns immediately; the `open` crate is removed.
- `technical/platform/font-name-table.md` — `platform::font_name` reads typographic family (name id 16, else 1), subfamily (17, else 2), and `OS/2` weight from TTF/OTF/TTC bytes without font-kit.
- `technical/platform/system-fonts.md` — `platform::system_fonts` lists installed families and loads a face (Regular, then weight 400); `fonts.rs` uses it and `font-kit` is gone.
- `technical/platform/known-paths.md` — `platform::config_dir` and `platform::home_dir` match `dirs` 5 env semantics for config, dialogs, and terminal cwd; the direct `dirs` dependency is removed.
- `technical/platform/system-locale.md` — `platform::get_locale` reads the OS locale (`GetUserDefaultLocaleName` or `LC_*`/`LANG`) for first-run language and PDF Letter vs A4; the `sys-locale` crate is removed.
- `technical/platform/console-interrupt.md` — `platform::ignore_ctrl_c` swallows console Ctrl+C (`SetConsoleCtrlHandler` / `SIGINT` only); Ctrl+Break and the PTY shell interrupt are unchanged; the `ctrlc` crate is removed.
- `technical/platform/single-instance.md` — Single-instance OS lock + `OK` handshake (#186); `--new-instance` / `allow_multiple_instances` skip; Windows `instance.port` sidecar.
- `technical/platform/qa-round2-clippy-hygiene.md` — Round 2 clippy: explicit `OpenOptions::truncate` on `instance.lock`; egui unit tests use `Context::run_ui` instead of deprecated `Context::run`.
- `technical/platform/forwarded-open-owning-viewport.md` — ISS-34: single-instance forwarded open raises `viewport_for_tab` (owning window), not last-focused; deferred X11 Focus after IPC.
- `technical/platform/linux-custom-title-bar-iss-54.md` — ISS-54: Linux X11 custom title bar double-click restore + drag-from-maximised; `PreMaximizeGeometry` temp storage; `title_bar_drag` state machine and deferred `StartDrag`.
- `technical/platform/emoji-rendering-limitation.md` — ISS-30: epaint outline-only emoji (no CBDT/COLR colour); U+FE0F zero-width via patched `vendor/epaint` + pre-warm filters in `src/fonts.rs`.
- `technical/files/session-persistence.md` - Session save/restore, crash recovery, identity-gated recovery, live-PID `session.lock` staleness, `--new-instance` session/config isolation, Quick note exit-dialog line, and workspace file-watcher external reload.
- `technical/files/session-restore-caret-only.md` — ISS-36: restore applies caret only (drops persisted selection); `Tab::apply_restored_caret_only`, `pending_restore_editor_reset`, `FerriteEditor::reset_transient_input_state` on first raw frame.
- `technical/files/iss-36-session-restore-typing-investigation.md` — ISS-36 SES-6 investigation: automated restore-then-type did not reproduce the buffer replacement; hardening from the caret, checkout, and anomalous-undo work; QA row needs a second sighting.
- `technical/files/recovery-conflict-banner.md` — Recovery-vs-disk banner hides when the live buffer matches the restore-time disk snapshot and shows again on a later edit (`recovery_conflict_banner_visible`).
- `technical/files/closed-tab-recovery.md` — Tab close deletes `recovery/<id>.json`, rewrites `session.recovery.json` to the live tab set, and prunes other recovery blobs (`discard_closed_tab_recovery`).
- `technical/files/clean-exit-recovery-prune.md` — Clean exit deletes `recovery/<id>.json` for open tabs that are no longer modified; dirty tabs keep blobs (`prune_non_dirty_recovery_blobs` in `on_exit`, ISS-23).
- `technical/files/line-ending-preservation.md` — Per-tab `LineEnding` detect/store/rejoin/save (#174); post-decode detection for UTF-16; dominant ending for new breaks/rejoins; mixed bytes preserved verbatim on save (ISS-50/EOL-9 closed by design).
- `technical/files/lossy-encoding-save.md` — #198: a legacy-encoding save that cannot represent a character is refused (no `&#NNNN;` bytes); the user can save as UTF-8 or cancel.
- `technical/files/encoding-switch-confirm.md` — #197: a dirty tab asks before the status-bar encoding picker re-decodes from the last saved bytes.
- `technical/files/reload-from-disk.md` — Explicit Reload from Disk (#149); undo step, `pending_toast`, large-file rope resync via `content_version`, terminal/loading guards; `reload_tab_by_id` → `apply_external_disk_reload`.
- `technical/files/file-watcher-own-save.md` — GIT-3: workspace watcher ignores own saves via recorded `(path, mtime, len)` (`OwnWriteRegistry`); 5 s TTL; filter in `handle_file_watcher_events` before external reload.
- `technical/editor/document-stats-list-detection.md` — Character-aware list-marker detection in `DocumentStats::is_list_item` (fixes #171 multi-byte panic).
- `technical/editor/document-outline.md` — Outline panel: heading tree build, collapse state, click-to-jump.
- `technical/editor/outline-heading-unescape.md` — CommonMark backslash-escape unescape for outline heading titles (#166); PUA placeholders encode escape index for order-independent restore.
- `technical/editor/rope-line-index.md` — `(line, col)` → char index via ropey line breaks (`rope_line_col_to_char_index`); go-to-line, paste insert, line ops; not `split('\n')` alone.
- `technical/editor/find-in-rendered.md` — Find next/prev scrolls Rendered/Split preview to the match (#175); Ctrl+F select-all query; Raw unchanged.
- `technical/editor/search-in-files-offsets.md` — Search-in-Files char vs byte offset contract (#178); regex literal search on original line; CRLF-safe document offsets; whole-word UTF-8 advance in find/replace.
- `technical/editor/unicode-casefold-literal-search.md` — ISS-44: per-char `fold_char` / `find_all_case_insensitive` in `util/casefold.rs` for literal Find/Replace and Search-in-Files (İ↔i); ß≠ss; regex mode unchanged.
- `technical/editor/indent-selection.md` — Raw Tab/Shift+Tab block indent/outdent (#177, ISS-51, ISS-67); any non-empty range (single- or multi-line) indents its lines instead of replacing text; outdent strips one leading `\t` before spaces; soft/hard insert from settings; multi-cursor; rendered list Tab not implemented (ISS-71).
- `technical/editor/undo-coalescing.md` — Typing-run undo merge via `record_with_meta` (700 ms); raw edits journal into `record_large_raw_edit` (no document `String`); focus/mode/caret-jump breaks; Split/Rendered fenced code blocks are one group on Done or focus-out.
- `technical/editor/architecture.md` — Rope is the only resident document. Large-file budget measured 2026-11-19: the 86 MB CSV sits at about 184 MB working set / 211 MB private about 10 seconds after launch, about 90 MB above an empty window. Not 1× the file.
- `technical/editor/auto-close-brackets.md` — Auto-pair, wrap, and skip-over; type-through and backtick/quote-run guards via `should_insert_auto_closer`; mermaid-fence and parenthesis caret regression tests.
- `technical/editor/ferrite-editor.md` — FerriteEditor widget architecture and input; Raw Enter is plain newline only—no list-marker continuation (ISS-49/STAT-3; Rendered uses `split_list_item`).
- `technical/editor/word-wrap.md` — Raw word wrap; Up/Down follow galley rows and keep a pixel column across short rows.
- `technical/editor/ferrite-editor-storage-checkout.md` — ISS-36: per-tab `Option<FerriteEditor>` slot (no `mem::replace` placeholder); `get_ferrite_editor_mut` returns `None` while checked out for `EditorWidget::show`.
- `technical/editor/anomalous-buffer-shrink-undo.md` — ISS-36: classify large one-frame buffer shrinks; error log + dedicated undo groups (`record_anomalous_buffer_shrink_groups`) so one Ctrl+Z restores pre-frame text; never blocks the edit.
- `technical/editor/primary-selection-paste.md` — Linux X11/Wayland primary selection (#183); 150 ms debounced publish; raw-editor middle-click paste; Linux-only setting.
- `technical/editor/spellcheck.md` — Spellcheck (#184): bundled en_US Hunspell, Markdown tokenizer (`MIN_SPELLCHECK_WORD_CHARS` 3, link text vs URL skips), worker; Settings toggle (off by default); raw-only 300-squiggle cap, context-menu suggestions, status-bar loading.
- `technical/editor/diagnostic-squiggle-wrap.md` — ISS-48: spell/LSP squiggles under wrapped lines via `rendering/squiggle.rs` (galley row `x_offset`, per-row segments); tests `cargo test --bin ferrite squiggle`.
- `technical/editor/diagnostic-hover-popup-guard.md` — SPL-3 / ISS-75: suppress raw diagnostic hover tooltips (spell “Unknown word”, LSP) while a context menu/popup is open; `any_popup_open` in `src/app/mod.rs` combines same-pass, memory-tracked and previous-frame popup state so the tooltip is suppressed before the context menu renders.
- `technical/editor/raw-table-column-guides.md` — ISS-61: Raw GFM table column guides per row from each line’s galley (`pos_from_cursor`); monospace keeps header continuous segments; wrap-off only with `TABLE_GUIDES_DISABLED_WRAP_REASON`; tests `cargo test --bin ferrite table_guides`.
- `technical/document-statistics.md` — Stats panel metrics, `DocumentStats` struct, and caching.
- `technical/markdown/rendered-edit-container-prefix.md` — Canonical `split_container_prefix` for Rendered/Split click-to-edit: seed without `>` / list markers, re-attach on commit; AST heading level and culled `end_line`.
- `technical/markdown/rendered-edit-source-range.md` - Span math for rendered paragraph/list commits (`block_replace_end_line`, `update_source_range`); fixes multi-line buffer duplication without bumping `source_epoch`.
- `technical/markdown/rendered-edit-flush.md` — `commit_pending_rendered_edits` before save, view switch, tab switch, session/recovery snapshot, and external-reload checks; status bar uses `rendered_session_pending_text` instead of committing every frame.
- `technical/markdown/rendered-session-write-through.md` — Per-frame write of dirty paragraph, list, heading, and table-cell sessions into `Tab::content`; code blocks mark unsaved without writing until commit.
- `technical/markdown/rendered-session-scope-and-seed.md` — Round-3 ISS-64/65/68: scope-stable `BlockRef::widget_id` (fixes arrow-nav focus re-grab in nested blocks), non-dirty `seed_block_text` cold seeds (no unsaved-on-open, no lossy heading rewrites), active-only live write-through, stale heading commit guard.
- `technical/markdown/rendered-edit-session-paragraphs-lists.md` - Plain paragraph/list session model; Enter commit+exit, Shift+Enter soft break, buffer resync, and commit-on-switch behaviour.
- `technical/markdown/preview-code-block-undo.md` — Rendered/Split fenced code blocks (#167 / ISS-40): buffer in `CodeBlockData`; tab `break_undo_group` at Edit and after commit; one undo step per session; debug log only on commit.
- `technical/markdown/preview-code-block-textedit-identity.md` — ISS-40 part 2: scoped `BlockRef::CodeBlock` TextEdit id, `sync_codeblock_data_from_parsed` keeps draft while focused; one-shot `request_focus`; harness `code_block_ten_keystroke_frames_keep_focus_and_chars`.
- `technical/markdown/code-block-selection-copy.md` — Rendered code block mouse selection copy (CPY-2 / ISS-39): one `LayoutJob` + selectable label; `selected_code_text` maps galley char range to raw bytes; header Copy unchanged.
- `technical/markdown/gfm-table-column-alignment.md` - GFM table per-column alignment in rendered view; `table_cell_galley_paint_pos` compensates galley offset and block-shifts short text within cell width.
- `technical/markdown/video-embed-parsing.md` - Video embed AST parsing; explicit `{{video URL}}` with optional `width`/`height` params, allowlist, and `source_text` round-trip.
- `technical/markdown/video-embed-rendering.md` - Video embed rendered view; WebView relay path, thumbnail fallback, `video_display_size()` sizing, and drag-resize handle with source write-back.
- `technical/markdown/html-entities.md` — Decode named/numeric HTML entities in Rendered/Split (#173); `html_entities.rs`; entity-only `HtmlInline` → `Text` at parse time.
- `technical/markdown/math-preview.md` — Preview `$...$` / `$$...$$` via pulldown-latex and formulary; cached texture; export leaves `math_dollars` off.
- `technical/markdown/github-html-block-subset.md` — Phase 1 block HTML (`<div align>`, `<details>`, `<br>`): parser coalescing, adjacent single-line div line remap/split (ISS-33), `extract_paragraph_content` inner slice, summary markup.
- `technical/markdown/github-html-subset.md` — GitHub HTML Phases 1–2 overview: sanitization, inline `<kbd>`/`<sup>`/`<sub>`/`<strong>`/`<em>`, sized `<img>`, renderer wiring.
- `technical/markdown/heading-inline-html-subset.md` — HTML-4: `<br>`/`<kbd>` (and related inline HTML) in ATX headings via `render_inline_content`; `heading_plain_text` for session seed; outline/folding strip.
- `technical/markdown/local-image-assets.md` — Local drag-drop + Rendered preview (#164/#182); fail/mtime texture cache; `assets_dir_for_write` (no CWD writes) + untitled Save As prompt; unique drop names; table-cell icon fallback; beside-doc `image.png`.
- `technical/markdown/clipboard-image-paste.md` — Paste OS clipboard image bytes to `./assets/` + `![](assets/…)` (#164); shared helpers with drag-drop; preview-lock / Raw-Split policy.
- `technical/markdown/smart-paste.md` — URL link/image smart paste; char-index selection replace (UTF-8 safe); paste/bracket event gates; clipboard image bytes; no remote fetch.
- `technical/markdown/autolink-rendered-styling.md` — Bare and `<https://…>` autolinks use the same link color/underline as `[text](url)` in formatted-block display (#ISS-26); `MarkdownLinkKind` + `parse_inline_markdown` autolink spans.
- `technical/markdown/inline-display-to-raw.md` — `InlineDisplaySpan` + `parse_inline_display_spans`; `map_displayed_to_raw` / table-cell and `FormattedBlockLayout::raw_cursor_at` click-to-edit caret mapping (ISS-52).
- `technical/markdown/formatted-link-open.md` — Ctrl/Cmd+click and middle-click on links in paragraphs, list items, and table cells open the target before click-to-edit (ISS-42); plain click still edits.
- `technical/markdown/rendered-arrow-navigation.md` — Arrow Up/Down between rendered blocks (#170); boundary leave from TextEdit; preview lock scrolls instead (ISS-76); status bar Ln/Col from the rendered caret (ISS-77); Split-safe focus.
- `technical/mermaid/parser-safe-slicing.md` — Panic-free mermaid delimiter slices (`slice_between`); inverted brackets fall through; corpus over `test_md/test_mermaid_*.md` + `test_flowcharts.md`.
- `technical/mermaid/dense-flowchart-layout.md` — Sugiyama tuning for heavy `&` fan-out; forward lanes grouped per `(from, to)` and clamped to the node box; sibling coords `.max(margin)`.
- `technical/mermaid/flowchart-subgraph-header-parsing.md` — Bare multi-word/CJK subgraph titles match mermaid.js; warning when an edge still uses the former first-token id.
- `technical/mermaid/inline-fit-to-pane.md` — Inline Mermaid fit-to-pane: `set_transform_layer` (not Scene), parent-clip, one `EguiTextMeasurer` measure, popup `layout_width`.
- `technical/mermaid/inline-fit-native-toggle.md` — Per-block session-only Fit width / Native size toggle on inline Mermaid headers.
- `technical/mermaid/sequence-autonumber-parsing.md` — Sequence `autonumber [start [step]]` / `off`; first whitespace token only (`autonumbering` rejected).
- `technical/mermaid/sequence-autonumber-rendering.md` — Per-message `sequence_number` from parse-time autonumber state; mid-diagram `autonumber off`; badges at arrow start with label offset; `EguiTextMeasurer` for fit width.
- `technical/mermaid/cjk-label-measure-paint-parity.md` — ISS-59: `EguiTextMeasurer` via `painter().layout_no_wrap`; measurer/paint ≤1.1×; box vs text gap from padding + `text_width_factor`; `mermaid::measure` tests.
- `technical/mermaid/issue-165-fixtures.md` — Manual QA and regression repros for #165 (fit-to-pane, dense layout, CJK titles, autonumber).
- `technical/mermaid/grokbot-round2-fidelity-decisions.md` — GrokBot ISS-32/59/60 go/no-go: defer subgraph hierarchy to 0.3.2; ISS-59/60 → tasks 17/16; maps to mermaid PRD §12 and round 2 close-out §8.
- `technical/viewers/csv-viewer.md` - CSV/TSV rendered table viewer; inline cell editing, Tab/Shift+Tab + arrow keyboard navigation, lazy parsing for large files, CSV-4 large-file banner predicate (`csv_large_file_raw_content_banner_visible`), and a full-content table-cache hash so a mid-file Raw edit survives the next cell commit (#196).
- `technical/viewers/csv-rainbow-oklch.md` — In-tree OKLCH → linear sRGB for CSV rainbow column tints (`oklch_to_linear_srgb`); 12 hues, chroma 0.04; `palette` crate removed.
- `technical/ui/settings-search-redesign.md` — Search-first Settings: stable `id_salt` per entry, frozen overview recents, Ctrl+F focus gate, sanitized `MAX_RECENTLY_CHANGED` (8).
- `technical/ui/settings-search-initial-focus.md` — ISS-18: defer search focus on tab open, merge same-frame `Event::Text` after `request_focus`, skip global shortcuts during chord capture.
- `technical/ui/settings-recently-changed-list.md` — Recently changed cap (8), keyboard rebind exclusion, and minimal-release T2-25 manual QA (ISS-16).
- `technical/ui/settings-keyboard-chip-search-count.md` — Live-search Keyboard chip counts matching shortcut rows (command, category, binding), not the single registry entry (ISS-15).
- `technical/ui/repaint-after-deferred-ui-updates.md` — ISS-24: explicit `request_repaint` after debounced Find, Settings edits, and search/chips when `repaint_on_widget_change` is off; Xvfb/llvmpipe was primary repro.
- `technical/ui/settings-esc-open-shortcut.md` — Settings special tab: Ctrl+, via `open_settings_tab` (not `show_settings`); Esc closes tab when no text field/capture/dialog focus (ISS-12).
- `technical/ui/settings-all-view-scroll.md` — ISS-14: All chip shows recents + Essentials only; content `ScrollArea` uses `auto_shrink([false,false])` + `max_height(available_height())` so long lists scroll in the tab.
- `technical/ui/status-bar.md` — Bottom bar: cached `Tab::text_stats()` via `content_version` (ISS-25), line ops/`record_edit` bumps, Vim label gated on `settings.vim_mode`.
- `technical/ui/emoji-font-fallback.md` — OS emoji font fallback on Proportional/Monospace for document text (#168); Phosphor UI icons unchanged.
- `technical/ui/settings-search-emoji-font.md` — ISS-29: Settings search `ferrite-settings-input` font (bundled Noto Emoji before OS color); Phosphor family inherits Proportional fallbacks for epaint replacement glyphs.
- `technical/ui/rendered-raw-fonts.md` — Separate Rendered-view font (`rendered_font_family`, None = same as editor) and keyed `custom:<name>` registry via `FontSelection` (#176).
- `technical/terminal/terminal-nerd-fonts.md` — Terminal font picker (`terminal_font_family`) and lazy Nerd Font PUA fallback with cell clipping (#185).
- `technical/terminal/terminal-settings-validation.md` — Non-blocking red hints for terminal startup command, prompt regex lines, and custom sound path (ISS-19); validators in `terminal_validation.rs`.
- `technical/ui/ribbon-window-control.md` - New Window icon in the ribbon right cluster (beside Export/Terminal); title-bar Window menu removed; `RibbonAction::NewWindow` wiring unchanged.
- `technical/ui/raw-editor-context-menu.md` - Raw FerriteEditor right-click menu (Copy/Cut/Paste/Select All/Undo); `EditorWidget` + app-level undo via `EditorOutput.request_undo`.
- `technical/ui/tab-context-menu.md` - Tab strip right-click menu; i18n labels (`tab.new_tab`/`tab.close`), hover rows via background-layer fill, content-sized popup in `action_registry.rs`.
- `technical/ui/command-palette.md` - Searchable command launcher (Alt+Space); deferred dispatch, fuzzy search, palette-only commands via unbound defaults.
- `technical/ui/preview-lock.md` - Per-tab preview read-only flag; padlock overlay, command-palette **Lock editing** toggle, session persistence, markdown/CSV/tree gating.

## Plans

- `technical/planning/dependency-replacement-assessment.md` — Direct-crate audit: what Ferrite calls, what leaves the tree if a crate goes, and which ones are worth owning; **Status** marks the PRD slice done and follow-ups open.
- `technical/planning/dependency-cuts-slice-record.md` — Where ROADMAP, CHANGELOG, and the assessment record the completed `prd-dependency-cuts` slice vs open syntect/git2 work.
- `technical/planning/unused-crate-removal.md` — Slice 1: `krilla-svg` and `poll-promise` dropped from `Cargo.toml`; `async-workers` is `tokio` only; `krilla` and `tiny-skia` unchanged.
- `technical/planning/comrak-default-features.md` — Slice 2: `comrak` 0.22 with `default-features = false`; parser + `SyntaxHighlighterAdapter` unchanged; Ferrite syntect HTML; neither comrak nor Ferrite depends on `clap`.
- `technical/planning/dependency-cuts-tree-gate.md` — Post-slice `cargo tree -i` acceptance for the ten removed crate names on the default host; optional `dirs` via `wry` under `--target all` only.
- `v0.3.2-plan.md` — v0.3.2 order and model split. Math preview, `notify` 8.2.2, and the `serde_norway` swap landed 2026-11-18. Large-file steps 1–3 landed 2026-11-19. The dependency-cut slice landed 2026-11-28. The 86 MB CSV sits at about 211 MB private about 10 seconds after launch (about 90 MB of commit for the rope). Wave 1 left is the #214 panic, then the 0.3.1 cosmetic bundle.

## Feature PRDs

- `ai-workflow/prds/prd-v0.3.2-large-file-memory-step1.md` — v0.3.2, implemented: large raw files stop keeping an undo snapshot and stop `to_string()`-ing the rope on open. Step 2 removed the remaining string. The commit-size number is in step 3.
- `ai-workflow/prds/prd-v0.3.2-large-file-memory-step2.md` — v0.3.2, implemented 2026-11-19: `Tab.document` is the only resident copy. A full string exists for save, export, or a scoped copy. The commit-size number is in step 3.
- `ai-workflow/prds/prd-v0.3.2-large-file-memory-step3.md` — v0.3.2, implemented 2026-11-19: large files skip the full-string fold and outline scans, snippet checks read the caret line, and the open path purges mimalloc once. Release commit for the 86 MB CSV is about 211 MB private (about 184 MB working set) about 10 seconds after launch, roughly 90 MB above an empty window.
- `ai-workflow/prds/prd-v0.3.2-math-preview.md` — v0.3.2: preview `$...$` / `$$...$$` via pulldown-latex and formulary (#191). Source stays LaTeX. No TeX engine, no PDF math.
- `ai-workflow/prds/prd-v0.3.2-local-media.md` — v0.3.2: drop still images, animated GIF/WebP, and local video/audio into a note; play the common formats in the rendered view; backlinks panel lists which notes point at each file.
- `ai-workflow/prds/prd-flowchart-orthogonal-routing.md` — v0.3.2 wave 2: in-tree orthogonal flowchart edges from the final rectangles, so `%% @pos` and a later drag recompute the same bends. No elkjs or mermaid.js.
- `ai-workflow/prds/prd-local-graph.md` — Local graph (v0.3.3 candidate): concentric neighborhood of the active note from the backlink index; global vault graph is a capped follow-up.
- `ai-workflow/prds/prd-dependency-cuts.md` — Implemented (2026-11-28): drop `krilla-svg` and `poll-promise`, turn off comrak's default features, and replace `palette`, `open`, `dirs`, `sys-locale`, `ctrlc`, `env_logger`, `clap`, and `font-kit` with in-tree helpers; fancy-regex and `git2` out of scope.
- `ai-workflow/prds/prd-task-board.md` — Task board: Hub tasks as To do / Doing / Done columns, saved as `.ferrite/tasks.md`; drag checks the box.

## Release QA (v0.3.1)

- `../031-closeout-prd.md` (repo root) — final 0.3.1 orchestrator queue: 2026-09-08 review blockers (Tier A) + GitHub issues #175–#186 (Tier B/C) with fix instructions per task.
- `ai-workflow/prds/prd-v0.3.1-qa-closeout.md` — GrokBot Linux QA close-out (round 1, ISS-1…29): config robustness (ISS-9), undo coalescing (ISS-6), auto-close/keyboard trio, session/recovery hygiene, Settings & rendered polish; buckets A/B fixed in `5325e9b`/`97347d3`, the rest by the orchestrator in `51f5a3a`.
- `ai-workflow/prds/prd-v0.3.1-qa-round2-closeout.md` — GrokBot QA round 2 (ISS-30…63): ISS-36 restore/typing data-loss investigation, rendered-edit commit timing & undo (ISS-39/40/41/52), links in blocks + adjacent `<div align>` (ISS-42/33), mermaid fidelity decisions (ISS-32/59/60), ISS-49/50 closed by design (task 18), search/spellcheck/locale minors, platform verification and GrokBot re-run gate; isolated rows fixed directly in `5eec844`. All 34 orchestrator tasks done in `221b6ae`; §9 GrokBot re-run executed 2026-11-09 (see round 3).
- `ai-workflow/prds/prd-v0.3.1-qa-round3-closeout.md` — GrokBot QA round 3 (ISS-64…75 from the November re-run): root causes for the rendered-session cluster (ISS-64 scope-dependent widget ids, ISS-65/68 dirty heading seed × round-2 write-through), raw Tab on single-line ranges (ISS-67), starved settings debounce (ISS-74), popup guard frame order (ISS-75), toast lifetime (ISS-72) — all fixed directly with tests; orchestrator tasks 1–3 (ISS-69 Linux embed origin, ISS-66 X11 paste follow-through, SES-3 Untitled-only window close), task 4 = 0.3.2 bundle; §8 decisions (ISS-70/71/73 by design or deferred); ship gate + GrokBot round-3 re-run gate.

### Archived manual lists (v0.3.1 shipped — do not run for 0.3.2)
- `archive/release-qa/` — manual suites for v0.2.6 through v0.3.0. The v0.3.0 regression matrix stays in `technical/platform/` because open rows (KBD-8, KBD-9, WIN-8) still cite its test IDs.
- `technical/platform/archive/v0.3.1-quick-manual-test.md` — ~30-minute Windows pass: GrokBot blockers (ISS-64/65/67/68/72/74/75 and earlier crash/data-loss rows) plus headline 0.3.1 features.
- `technical/platform/archive/v0.3.1-minimal-release-test.md` — ~60-minute prioritized 0.3.0→0.3.1 manual pass (Tier 1 crash/data-loss, Tier 2 headline features, Tier 3 smoke); stale "KNOWN BUG until PRD lands" notes removed.
- `technical/platform/archive/v0.3.1-total-test.md` — Exhaustive manual checklist for the whole v0.3.1 release (merges the three archived lists); the reference GrokBot ran.
- `technical/platform/archive/v0.3.1-assessment.md` — 2026-08-08 pre-release AI review: release blockers (all fixed), bug findings by severity, docs gaps, verification matrix.
- `technical/platform/archive/iss-13-terminal-shell-settings-triage.md` — ISS-13: no Settings shell picker in `prd-v0.3.0`; Windows shell choice is terminal panel + menu; minimal-release row 29 wording corrected.
- `technical/platform/archive/` — superseded lists kept for provenance only: `v0.3.1-test-checklist.md` (feature wave), `v0.3.1-leftover-closeout-qa.md` (#171/#174/#173/#175/#170/#149/#177/#168/#164/#154), `v0.3.1-mermaid-manual-qa.md` (#165/#166 rows). Do not run separately.

### GrokBot (autonomous Linux QA)
- `../grokbot/README.md` (repo root) — Layout of the GrokBot material (October + November reports, re-run hand-offs, notes, evidence zips, superseded snapshots), assessment of both runs, fix-commit map incl. round 3, next steps.
- `../grokbot/New/qa-report-v0.3.1-linux.md` — October canonical QA report at `8e6ef50` (198 rows, ISS-1…63) with the **Status** column filled for round 1, `5eec844` and round 2.
- `../grokbot/New/rerun-v0.3.1-round2.md` — Round-2 hand-off GrokBot executed in November (superseded by the round-3 doc).
- `../grokbot/november/qa-rerun2-report-v0.3.1-linux.md` — November re-run report at `221b6ae` (98 rows, 65 PASS / 23 FAIL; ISS-64…75) with **Status** columns on §5 issues and §6 PARTIALs from the round-3 triage.
- `../grokbot/november/rerun-v0.3.1-round3.md` — Round-3 hand-off GrokBot executed (rendered session, raw/settings/popup, ISS-66 diagnostics, ISS-69 after task 1, fixture / by-design rows, §6 re-tests); superseded by the round-4 doc.
- `../grokbot/november/rerun3/qa-rerun3-report-v0.3.1-linux.md` — Round-3 report at `8c9c2d5` (40 rows, 24 PASS / 4 FAIL; ISS-76…79); source of the round-4 direct fixes.
- `../grokbot/november/rerun-v0.3.1-round4.md` — Round-4 hand-off GrokBot executed against `e56243c` (ISS-76/77/78 arrow nav + status bar + locked preview, ISS-79 Mermaid curve, SES-3 window close, sanity rows); Section E still lists the ISS-69 YouTube rows.
- `../grokbot/november/rerun4/qa-rerun4-report-v0.3.1-linux.md` — Round-4 report at `e56243c` / HEAD `1ad150b` (33 rows, 22 PASS / 0 FAIL / 1 PARTIAL / 10 BLOCKED, no ISS-80+); ISS-76…79 and SES-3a–h fixed; only ISS-69 (task 1) still blocks the Linux gate.
- `technical/platform/archive/v0.3.1-grok-bot-qa-brief.md` — Original hand-off brief for an autonomous Linux agent: build `0.3.1-experimental`, run the automated gate + minimal/total checklists with Linux translations, extra rows for #176/#178/#183–#186, and the report format.
- `technical/platform/archive/grokbot-qa-tier-a-rerun.md` — Ship gate: Windows agent preflight (`cargo test --bin ferrite`, clippy); Linux Xvfb re-run checklist for ISS-2/5/6/7/9 rows and QA report updates.
- `technical/platform/archive/grokbot-qa-tier-b-status.md` — Tier B closeout (round 1 tasks 22–27) for ISS-12/13/14/18/24/29/54 with links to feature docs; statuses now also in the canonical report.
- `technical/platform/archive/grokbot-qa-round2-rerun-gate.md` — Round 2 close-out GrokBot handoff, QA report Status semantics, and §9 ship gate; FAILs become new issues.

## Agent prompts (paste into a new chat)

- `ai-workflow/prompts/issue-196-csv-stale-cache.md` — #196: CSV table cache must use the full-content hash so a mid-file Raw edit survives the next cell commit.
- `ai-workflow/prompts/issue-197-encoding-discards-edits.md` — #197: status-bar encoding change must ask before re-decoding a dirty tab from the last saved bytes.
- `ai-workflow/prompts/issue-198-encoder-errors-on-save.md` — #198: refuse a lossy legacy-encoding save (`&#NNNN;`) and offer UTF-8 or cancel.
- `ai-workflow/prompts/serde-yaml-replacement.md` — Replace abandoned `serde_yaml` 0.9 with `serde_norway` 0.9. One branch. Do not take `noyalib` or `serde_yml`.
- `ai-workflow/prompts/notify-8-upgrade.md` — Bump `notify` 6.1.1 to 8.2 (`RecommendedWatcher`, default features). Notify 9 is still a release candidate; do not take it.

## i18n
- `i18n/mermaid-toggle-locale-keys.md` — English base strings for the hover-revealed Fit/Native header toggle on inline Mermaid blocks.
