# Ferrite Roadmap

Forward-looking plan for Ferrite — what we're building next. **Shipped releases:** [CHANGELOG.md](CHANGELOG.md) (**latest tagged release: [v0.3.1](CHANGELOG.md#031---2026-11-11)**, November 11, 2026). Next work is v0.3.2.

---

## Recently Completed — v0.3.1 !

**Theme:** Mermaid wave 2, rich embeds, multi-window, data/table UX, GitHub HTML subset, and polish — **not LSP** (deferred to v0.3.2+).

**PRD:** [`docs/ai-workflow/prds/prd-v0.3.1.md`](docs/ai-workflow/prds/prd-v0.3.1.md) · **Changelog:** [CHANGELOG.md](CHANGELOG.md) § [0.3.1](CHANGELOG.md#031---2026-11-11)

### Shipped highlights

| Area | What landed |
|------|-------------|
| **Mermaid** | Git graph rewrite, mmdr evaluation (partial-adopt), `@pos` manual layout, FC-83b / `linkStyle interpolate`; **diagram popup viewer** (zoom/pan, Select/Hand modes); subgraph title width stabilized ([#159](https://github.com/OlaProeis/Ferrite/pull/159)); **fidelity wave ([#165](https://github.com/OlaProeis/Ferrite/issues/165))**: inline fit-to-pane + Fit/Native toggle, `sequenceDiagram autonumber`, multi-word/CJK subgraph titles, dense-layout spacing improvements |
| **Embeds** | YouTube wry WebView (custom-protocol relay page + iframe; Error 153 fixed on Windows) + thumbnail fallback ([#119](https://github.com/OlaProeis/Ferrite/issues/119)); modal/overlay z-order occlusion; navigation allowlist + popup→browser hardening; primary-window-only playback (thumbnail fallback in secondary windows). **Linux/WebKitGTK Error 153 (QA ISS-69) is deferred to v0.3.2** |
| **Multi-window** | New Window, per-window tabs, session v2, focused-window routing ([#125](https://github.com/OlaProeis/Ferrite/issues/125)). **Panic `working window must exist` ([#214](https://github.com/OlaProeis/Ferrite/issues/214)) is tracked for v0.3.2** |
| **Tables & CSV** | GFM column alignment ([#140](https://github.com/OlaProeis/Ferrite/issues/140)); CSV rendered cell editing MVP **with Tab / Shift+Tab + arrow cell navigation** (arrows stay inside the grid); raw-mode column guides; full-content table-cache hash so a mid-file Raw edit survives the next cell commit ([#196](https://github.com/OlaProeis/Ferrite/issues/196)) |
| **GitHub HTML** | Phases 1–2 (`<div align>`, `<details>`, `<kbd>`, `<sup>`/`<sub>`, sized images); post-ship parser/render fixes (inline coalesce panic, single-line divs, center alignment, AST inline display). Fixture: [`test_md/test_github_html.md`](test_md/test_github_html.md) |
| **Settings** | **Search-first Settings redesign** — instant search across all settings incl. keyboard shortcut names (Ctrl+F / Esc), category filter chips with live match counts, Recently Changed + Essentials default view, About moved to a corner-button popup; monolithic `settings.rs` split into a declarative registry + per-section modules (`src/ui/settings/`) |
| **Editor UX** | Preview lock ([#144](https://github.com/OlaProeis/Ferrite/issues/144)); **Alt+Z** word wrap ([#145](https://github.com/OlaProeis/Ferrite/issues/145)); click-to-edit layout parity; **Markdown quick-reference cheat sheet** (ribbon MD button → Settings deep-link); ribbon **Back to previous tab**; **Tab / Shift+Tab indent/outdent** ([#177](https://github.com/OlaProeis/Ferrite/issues/177)); **emoji font fallback** ([#168](https://github.com/OlaProeis/Ferrite/issues/168)); **rendered Arrow Up/Down navigation** ([#170](https://github.com/OlaProeis/Ferrite/issues/170), locked preview scrolls — ISS-76; status bar follows the caret — ISS-77); **Find scrolls Rendered/Split to match** ([#175](https://github.com/OlaProeis/Ferrite/issues/175)); **spellcheck** ([#184](https://github.com/OlaProeis/Ferrite/issues/184), off by default); separate Rendered font ([#176](https://github.com/OlaProeis/Ferrite/issues/176)); terminal font + lazy Nerd Font fallback ([#185](https://github.com/OlaProeis/Ferrite/issues/185)); Linux primary-selection paste ([#183](https://github.com/OlaProeis/Ferrite/issues/183)) |
| **Leftover closeout fixes** | CRLF preservation ([#174](https://github.com/OlaProeis/Ferrite/issues/174)); HTML entities ([#173](https://github.com/OlaProeis/Ferrite/issues/173)); Document Stats multi-byte panic ([#171](https://github.com/OlaProeis/Ferrite/issues/171)); local drag-drop images + **clipboard image paste** ([#164](https://github.com/OlaProeis/Ferrite/issues/164)); outline heading unescape ([#166](https://github.com/OlaProeis/Ferrite/issues/166)); split-view undo corruption ([#167](https://github.com/OlaProeis/Ferrite/issues/167)); rendered-copy extra spaces ([#162](https://github.com/OlaProeis/Ferrite/issues/162)) |
| **Files & platform closeout** | **Reload from Disk** ([#149](https://github.com/OlaProeis/Ferrite/issues/149)); **macOS Finder Open With** ([#154](https://github.com/OlaProeis/Ferrite/issues/154)); allow multiple instances / `--new-instance` ([#186](https://github.com/OlaProeis/Ferrite/issues/186)); encoding switch asks on a dirty tab ([#197](https://github.com/OlaProeis/Ferrite/issues/197)); legacy-encoding save refuses unmappable characters ([#198](https://github.com/OlaProeis/Ferrite/issues/198)) |
| **Community UI** | Tab strip right-click menu + path tooltip ([PR #150](https://github.com/OlaProeis/Ferrite/pull/150)); outline tree visual polish ([PR #151](https://github.com/OlaProeis/Ferrite/pull/151)); test build fixes ([PR #152](https://github.com/OlaProeis/Ferrite/pull/152)); Linux WebView CI deps ([PR #156](https://github.com/OlaProeis/Ferrite/pull/156)); open local markdown links in file manager ([PR #157](https://github.com/OlaProeis/Ferrite/pull/157)); Mermaid popup viewer, frontmatter properties card, markdown cheat sheet, previous-tab button ([PR #158](https://github.com/OlaProeis/Ferrite/pull/158)); Mermaid subgraph title width ([PR #159](https://github.com/OlaProeis/Ferrite/pull/159)); Windows git-status fixes ([PR #160](https://github.com/OlaProeis/Ferrite/pull/160), [PR #161](https://github.com/OlaProeis/Ferrite/pull/161)) — [@starSumi](https://github.com/starSumi) |
| **Linux QA close-out** | Four autonomous GrokBot rounds on Debian 13 / X11 (`ISS-1` … `ISS-79`): settings-file corruption safety (tolerant load, corrupt-file rename, atomic save), typing-run undo coalescing, rendered-edit write-through and commit-before-save, session/recovery hygiene, default-shortcut collisions (Close Workspace → **Shift+F12**, Numbered List → **Ctrl+Shift+7**), plus the crash, rendered-view, search, spellcheck, and Settings fixes listed in CHANGELOG § Fixed → *Linux QA close-out*. Reports and fix-commit map: [`grokbot/README.md`](grokbot/README.md) |
| **Files** | External open fallback ([#142](https://github.com/OlaProeis/Ferrite/issues/142)); file tree polish ([#135](https://github.com/OlaProeis/Ferrite/issues/135)); open local markdown links in OS file manager ([#157](https://github.com/OlaProeis/Ferrite/pull/157)) |
| **Version control** | Windows git-status fixes: verbatim (`\\?\`) repo paths + defensive untracked-file detection (`src/vcs/git.rs`) |
| **Code Run** | Shell dispatch hardening, blake3 run-state keying, waiting placeholder, stderr copy/insert parity |
| **Runtime visibility** | Stats tab runtime modules (Phase 1, read-only) |
| **Platform (Tier C)** | Optional native title bar ([#115](https://github.com/OlaProeis/Ferrite/issues/115)); Inno Setup installer (unsigned, MSI recommended) |
| **Fix** | Windows single-instance foreground ([#147](https://github.com/OlaProeis/Ferrite/issues/147), [PR #148](https://github.com/OlaProeis/Ferrite/pull/148)); title-bar drag-to-unmaximize + maximize top-overhang clipping ([#153](https://github.com/OlaProeis/Ferrite/issues/153) follow-up); video embed drag-resize snap-back |
| **Session / exit** | Don't Save on exit no longer resurrects discarded buffers on restart; Save-all on exit/window-close; autosave cleanup on discard; multi-window dialog cleanup fixes; window-manager close of a secondary window (SES-3). See [`session-persistence.md`](docs/technical/files/session-persistence.md) |
| **Rendered editing (late)** | List items render nested paragraphs, code, quotes, and tables and keep hard-wrapped continuation lines; Shift+Enter in a paragraph replaces only the lines that block wrote (no longer deletes the blocks below). Untitled image paste/drop opens Save As instead of writing into the process working directory |

**Explicitly deferred:** LSP integration (all phases) → **v0.3.2+** (remains behind the `lsp` Cargo feature flag). Tier C follow-ups (Stats Phase 2, word-wrap toolbar icon, Mermaid drag-reposition, dense flowchart layout parity) → v0.3.2. File-tree **Open with system default** landed on `0.3.2-experimental` ([PR #205](https://github.com/OlaProeis/Ferrite/pull/205)).

Full user-facing list: [CHANGELOG.md](CHANGELOG.md) § [0.3.1](CHANGELOG.md#031---2026-11-11).

### v0.3.1 release checklist

Tagged as [v0.3.1](https://github.com/OlaProeis/Ferrite/releases/tag/v0.3.1) on November 11, 2026. Checked rows shipped in that tag. The Zen Mode discoverability row did not.

- [x] **Windows 11 custom title bar: double-click restore disables move/resize** ([#153](https://github.com/OlaProeis/Ferrite/issues/153)) — `StartDrag` guarded on double-click frames (`app/title_bar.rs`). Not reproduced on Windows 10.
- [x] **Custom title bar: drag-to-unmaximize + maximize top-overhang clipping** ([#153](https://github.com/OlaProeis/Ferrite/issues/153) follow-up) — Dragging a maximized title bar restores then moves the window; `maximized_top_overhang()` compensates the borderless overhang so controls are not clipped. Unit-tested.
- [x] **Video embed drag-resize snapped back on release** — Resize now accumulates per-frame deltas (`accumulate_resize`) instead of recomputing from drag-start each frame. Regression-tested.
- [x] **Pre-release audit fixes (2026-08-08)** — Reload-from-disk encoding corruption + silent rendered-edit discard; clipboard-paste and line-ops multi-byte panics; rendered arrow-nav block truncation; multi-cursor Tab corruption; Mermaid estimated-metrics cache poisoning. All regression-tested; see [CHANGELOG § Pre-release review fixes](CHANGELOG.md) and [`v0.3.1-assessment.md`](docs/technical/platform/archive/v0.3.1-assessment.md).
- [x] **Bump crate version `0.3.0` → `0.3.1`** — `Cargo.toml` + `Cargo.lock` updated. CHANGELOG heading is `[0.3.1] - 2026-11-11` and the compare link is `v0.3.0...v0.3.1`.
- [x] **Land the pre-tag working tree** — Encoding dialogs ([#197](https://github.com/OlaProeis/Ferrite/issues/197), [#198](https://github.com/OlaProeis/Ferrite/issues/198)), CSV cache hash ([#196](https://github.com/OlaProeis/Ferrite/issues/196)), CSV arrow keys stay in the grid, rendered list/paragraph source-range fixes, and the matching locale keys.
- [x] **Clear new build warnings** — Removed or `cfg`'d the Windows `cargo build` dead-code warnings (test-only helpers, Linux-only title-bar and primary-selection paths, unused video/task helpers).
- [ ] **Zen Mode & centered column discoverability** ([#163](https://github.com/OlaProeis/Ferrite/issues/163)) — MarkText migrants expect a centered text column; Zen Mode (F11) bundles distraction-free chrome hiding with centering, but the name does not surface that. **Investigate:** emphasize **Maximum line width** on the Welcome screen (default already 100 chars for new installs); optional **Center content** toggle decoupled from Zen Mode; align Zen column default with max-line-width preset; cross-link Zen Mode ↔ line width in Settings → Editor / Appearance. **Partly done:** with a maximum line width set, the Rendered view now centers its column in normal mode too ([PR #158](https://github.com/OlaProeis/Ferrite/pull/158)); the discoverability items above are still open.
- [x] **Linux YouTube Error 153** (QA ISS-69) — **deferred to v0.3.2.** v0.3.1 ships with the thumbnail fallback on Linux. Windows WebView2 playback is unchanged. Spec: task 1 of [`prd-v0.3.1-qa-round3-closeout.md`](docs/ai-workflow/prds/prd-v0.3.1-qa-round3-closeout.md).
- [x] **Round-4 GrokBot re-run** — Executed against `e56243c`: 22 PASS / 0 FAIL / 1 PARTIAL / 10 BLOCKED, no ISS-80+. Report: [`grokbot/november/rerun4/qa-rerun4-report-v0.3.1-linux.md`](grokbot/november/rerun4/qa-rerun4-report-v0.3.1-linux.md). The PARTIAL/BLOCKED rows are the still-open Linux YouTube embed (ISS-69), not new product bugs.
- [x] **Windows manual pass** — Reported done on 2026-11-11 (quick list in [`v0.3.1-quick-manual-test.md`](docs/technical/platform/archive/v0.3.1-quick-manual-test.md)). The checklist file itself may still show empty boxes; do not treat those boxes as the source of truth after this note.
- [x] **CSV arrow keys stayed inside the grid** — Arrow navigation no longer moves keyboard focus into a neighboring panel (the Tasks description). The highlight clamps at the table edges. Regression-tested (`csv_arrow_keys_stay_on_the_table`).

---

## Known Issues

### FerriteEditor Limitations
With the v0.2.6 custom editor, most previous egui TextEdit limitations are resolved. Remaining issues:

- [x] **IME candidate box positioning** ([#15](https://github.com/OlaProeis/Ferrite/issues/15), [#103](https://github.com/OlaProeis/Ferrite/issues/103)) - Fixed in v0.2.8. Applied `layer_transform_to_global()` to IME coordinates.
- [x] **IME backspace deleting text** ([#91](https://github.com/OlaProeis/Ferrite/issues/91)) - Fixed in v0.2.7. Backspace during IME composition no longer deletes editor text.
- [ ] **Wrapped line scroll stuttering** - Scrolling through documents with many word-wrapped lines still shows micro-stuttering. Likely related to per-line galley layout cost or height cache granularity. Needs further investigation.

### Deferred
- [x] **Bidirectional scroll sync** — **Shipped in v0.3.0.** Split-view live sync with line+fraction anchors, idle snap (~120ms), top/bottom boundaries, minimap footer **Sync** / **2-way**, and mode-toggle (Ctrl+E) hybrid sync. See [`docs/technical/sync-scrolling.md`](docs/technical/sync-scrolling.md).
- [ ] **New file templates** - Optional frontmatter templates when creating new markdown files. Deferred from v0.2.7.

### Platform & Distribution
- [x] **macOS Gatekeeper blocking** ([#93](https://github.com/OlaProeis/Ferrite/issues/93)) - Fixed: CI now packages proper `.app` bundle via `cargo-bundle`.
- [ ] **macOS 15.x Gatekeeper on unsigned GitHub releases** ([#130](https://github.com/OlaProeis/Ferrite/issues/130)) - GitHub CI `.app` artifacts are **unsigned** (Apple Developer Program not planned). Users may need quarantine removal or **Open Anyway**. Documented: [`docs/install/macos.md`](docs/install/macos.md). Workaround docs remain the long-term approach.
- [ ] **Wayland keyboard input on Ubuntu 24.04** ([#106](https://github.com/OlaProeis/Ferrite/issues/106)) - **KBD-8** not yet verified on Ubuntu 24.04 Wayland (v0.3.1 matrix re-run); issue stays open. Workaround for affected builds: `WAYLAND_DISPLAY= ferrite`.
- [ ] **macOS Sonoma keyboard input** ([#111](https://github.com/OlaProeis/Ferrite/issues/111)) - **KBD-9** not yet verified on Sonoma hardware (v0.3.1 matrix re-run); issue stays open.
- [ ] **Windows 11 borderless window offset** ([#112](https://github.com/OlaProeis/Ferrite/issues/112)) - Fixed in v0.2.8 with `.with_transparent(true)` DWM workaround. **WIN-1…WIN-7** pass on Win11 with egui 0.34.2; **WIN-8** (Intel iGPU) row still open — close #112 after dedicated hardware retest.
- [x] **Windows title-bar double-click restore breaks move/resize** ([#153](https://github.com/OlaProeis/Ferrite/issues/153)) - Fixed for v0.3.1. Windows 11 (reported); not reproduced on Windows 10. Guard `StartDrag` on double-click / while maximized in custom title bar.

### Terminal
- [x] **CJK double-width character overlap in terminal** ([#110](https://github.com/OlaProeis/Ferrite/issues/110)) - Fixed in v0.2.8. Added `unicode-width` crate, 2-column cursor advancement, wide char rendering spanning 2 cells.

### Rendered View Limitations
- [x] **Slow rendering on large documents** ([#105](https://github.com/OlaProeis/Ferrite/issues/105)) - Fixed in v0.2.8. AST caching, viewport culling, block height cache, and lazy estimation bring large-file rendered view to usable performance.
- [x] **Mermaid flowchart edges cross node boxes** ([#83](https://github.com/OlaProeis/Ferrite/issues/83), FC-83a) — **Landed for v0.3.0.** Obstacle-aware forward routing, orthogonal back-edge side channels at `BACK_EDGE_LOOP_MARGIN = 24 px`, painter sizing from actual node/subgraph bounds (no clipped loops), asymmetric back-edge padding (loop clearance only on the side that needs it), TD/BT layer centering on `max_cross_size` (fixes large left gap / right-shifted diagrams in wide containers), parallel back-edge lanes (`E → B` and `F → B` no longer merge), inner `E → B` exits top-outer corner and rises vertically along the source edge before entering Preview at side-centre, and `{decide}` snaps under Preview via alone-on-layer barycenter shift. Same-layer sibling overlap (coffee-machine `C/H`, `D/G`) fixed via `resolve_layer_overlaps` safety net. Docs: [`flowchart-edge-obstacle-routing.md`](docs/technical/mermaid/flowchart-edge-obstacle-routing.md), [`flowchart-layout-algorithm.md`](docs/technical/mermaid/flowchart-layout-algorithm.md). **FC-83b** and `linkStyle interpolate basis` shipped in v0.3.1 — see [`flowchart-fa-labels.md`](docs/technical/mermaid/flowchart-fa-labels.md), [`flowchart-linkstyle-interpolate.md`](docs/technical/mermaid/flowchart-linkstyle-interpolate.md).
- [x] **Double-click / stuck edit in rendered WYSIWYG** — **Shipped in v0.3.0** (Tasks 94–105). Consolidated `RenderedEditSession` coordinator: one-click block switching, stable `source_epoch` widget ids, formatted click-to-edit lifecycle, tables on session model, split-view parity, block-commit undo. Manual acceptance: RS-1…RS-7 in [`v0.3.0-regression-matrix.md`](docs/technical/platform/v0.3.0-regression-matrix.md) §3.12. Hub: [`rendered-edit-session.md`](docs/technical/markdown/rendered-edit-session.md).
- [x] **Task list checkbox scroll jump** — Toggling `- [ ]` / `- [x]` in rendered/split view no longer shifts scroll position when the user has not scrolled. Viewport culling reuses layout when block line ranges are unchanged; checkbox clicks no longer trigger scroll cooldown. See [`task-list-checkbox.md`](docs/technical/markdown/task-list-checkbox.md), [CHANGELOG.md](CHANGELOG.md) § 0.3.0 Fixed.
- [x] **Click-to-edit cursor drift on mixed-format lines** — v0.3.1 shipped shared `FormattedBlockLayout` + per-block `layout_wrap_width` (Tasks 22–23). Residual edge cases on heavy inline nesting may remain; see [`rendered-edit-session-formatted-layout.md`](docs/technical/markdown/rendered-edit-session-formatted-layout.md).

### Executable Code Blocks (v0.3.0+)
Core Run (shell + Python, inline output, timeout, **Stop**) works for typical use; manual checklist: [`test_md/test_code_execution.md`](test_md/test_code_execution.md). v0.3.1 hardening (interpreter dispatch, blake3 run-state keying, waiting placeholder, stderr copy/insert parity) landed; see [`code-block-run.md`](docs/technical/markdown/code-block-run.md).

---

## Planned Features

### v0.3.1 follow-ups → v0.3.2

v0.3.1 shipped on November 11, 2026 — see [Recently Completed — v0.3.1](#recently-completed--v031) and [CHANGELOG § 0.3.1](CHANGELOG.md#031---2026-11-11). Remaining items from the v0.3.1 PRD that did not ship:

#### Platform verification (carry-over)
- [ ] **Close** [#106](https://github.com/OlaProeis/Ferrite/issues/106) (Ubuntu 24.04 Wayland, KBD-8) once verified on real hardware.
- [ ] **Close** [#111](https://github.com/OlaProeis/Ferrite/issues/111) (macOS Sonoma, KBD-9) once verified on Sonoma hardware.
- [ ] **Close** [#112](https://github.com/OlaProeis/Ferrite/issues/112) (Windows borderless Intel iGPU, WIN-8) once verified on dedicated hardware.

#### CSV rendered editing follow-ups
*(Tab / Shift+Tab between cells shipped in v0.3.1 via shared `table_cell_nav`. Arrow keys stay inside the grid.)*
- [ ] **Add/remove rows & columns** — Toolbar controls.
- [ ] **Large-file rendered editing** — Row-level patch or load-on-first-edit.

#### Mermaid follow-ups
- [ ] **Drag-to-reposition** in rendered view with `%% @pos` write-back to source.
- [ ] **Extensible embed system** — Future providers (Vimeo, etc.) beyond YouTube.

#### Linux YouTube embed
- [ ] **Error 153 on WebKitGTK** (QA ISS-69) — Give the relay page an HTTP origin YouTube will accept. Windows is already fixed. Until then, Linux shows the thumbnail and opens the video in the browser.

#### Memory & runtime — Stats panel Phase 2
- [ ] **Per-family font unload** and **Clear Mermaid cache** actions in the Stats tab. See [`stats-runtime-modules.md`](docs/technical/ui/stats-runtime-modules.md).

#### Editor UX (Tier C)
- [ ] **Word wrap toolbar/ribbon icon** ([#145](https://github.com/OlaProeis/Ferrite/issues/145)) — Alt+Z + command palette ship; icon deferred.
- [x] **File tree context menu: Open with system default** ([#142](https://github.com/OlaProeis/Ferrite/issues/142), [PR #205](https://github.com/OlaProeis/Ferrite/pull/205)) — Right-click a file to open it in the OS default app. A normal click still opens it in Ferrite. Thanks [@SeanShaffer88](https://github.com/SeanShaffer88).

#### Settings redesign follow-ups
*(Search-first redesign shipped in v0.3.1: registry, instant search, filter chips, Recently Changed + Essentials, About popup.)*
- [ ] **Modified-from-default indicators** — Highlight settings that differ from defaults, with per-setting reset.
- [ ] **Welcome screen on the registry** — Reuse the settings registry's featured entries so Welcome and Settings "Essentials" can't drift apart.
- [ ] **Localized search keywords** — Keyword synonyms are English-only today; localized labels already match in every language.

#### Raw table guides follow-ups
- [ ] **Galley-accurate widths** — Match rendered table `layout_no_wrap` for proportional fonts.
- [ ] **Split-view cache warming** — Reuse measured widths from rendered table layout.

---

### v0.3.2 - LSP, Large-file Memory, FerriteEditor Crate, Mermaid Crate, GitHub HTML Phase 3 & Format Coverage

**Theme:** Ship LSP for real (deferred from v0.3.1), keep large-file RAM at one rope (landed), keep cutting third-party crates (first slice landed), extract the text editor and Mermaid renderer as reusable crates, fill in the GitHub HTML rendering tail, and broaden the file-type viewer set.

**Implementation plan:** [`docs/v0.3.2-plan.md`](docs/v0.3.2-plan.md). Math preview and the `serde_norway` swap landed 2026-11-18. Large-file memory steps 1–3 landed 2026-11-19. The first dependency-cut slice landed 2026-11-28 and ships in this release. `notify` 8.2.2 is on branch `notify-8` and is not in this tree yet. Wave 1 left is the [#214](https://github.com/OlaProeis/Ferrite/issues/214) multi-window panic, then the leftover 0.3.1 cosmetic bundle. Later waves stay sequenced there so the editor crate, Mermaid extraction, LSP, and HTML phase 3 do not start early.

#### Local media (wave 2)

- [ ] **Images, video, and audio in one note, with two-way file links** — Drop copies the file into `assets/` and the rendered view shows it. Still images gain `bmp`, `tiff`, `ico`, `tga`, and `qoi`, and animated GIF/WebP play. Video and audio insert `{{video}}` / `{{audio}}`; `mp4`, `webm`, `mp3`, `wav`, `ogg`, and `m4a` play in the existing WebView, and other extensions get an Open card. The backlinks panel lists which notes point at each file. The link is written once, in the note. Spec: [`prd-v0.3.2-local-media.md`](docs/ai-workflow/prds/prd-v0.3.2-local-media.md).

#### Before the v0.3.2 tag

- [ ] **Land the Weblate translations, then reset Weblate** — Do this when cutting the release, not before. Both Hosted Weblate components are locked (2026-11-29). Weblate is still on the June English file (`f69219b`, 26 unpushed translation commits) and has not seen the new strings. The rescue is local branch `i18n/weblate-rescue` (worktree `G:\DEV\markDownNotepad-weblate-rescue`): those translations merged by key, empty strings omitted, Italian added from the 132 strings that already existed. Rebase that branch onto the release commit so the 0.3.2 English keys are in the template, review, and merge to `master`. Then on Weblate press **Reset** so it matches `master`, and unlock. Do not press **Push** or **Update** — that merges the old 26 commits back onto the rewritten files. French and Tamil had no translated strings and were left off the branch.

#### Bug fixes

- [ ] **Panic: `working window must exist`** ([#214](https://github.com/OlaProeis/Ferrite/issues/214)) — The root frame records tab activation before `working_window_id` is pinned to a window that is still in the list. After New Window, a focus change, or a closed secondary window, that id can point at a window already removed, and `context_window()` aborts the process (`track_tab_activation` → `active_tab()`). Reported on Xubuntu with v0.3.1 by [@animaone](https://github.com/animaone). v0.3.2 retargets a missing working window (focused window, otherwise the primary) and samples tab activation after that.
- [ ] **GPU memory grows without bound on Linux/NVIDIA** ([#218](https://github.com/OlaProeis/Ferrite/issues/218), [emilk/egui#9286](https://github.com/emilk/egui/issues/9286)) — NVIDIA's OpenGL threaded optimizations retain VRAM and RAM across `egui_glow`'s normal per-frame `glBufferData`/`glDrawElements`/`glXSwapBuffers` loop (reproduced in stock `egui_demo_app` 0.34.2 on `glow,x11` up to 7.4 GiB; `apitrace leaks` is clean; `wgpu` stays flat). Reported on `0.3.2-experimental` by [@FrankFischer](https://github.com/FrankFischer). `__GL_THREADED_OPTIMIZATIONS=0` stops both VRAM and RAM growth completely. Plan: set `__GL_THREADED_OPTIMIZATIONS=0` on Linux early in `main()` when unset by the user, and confirm with [@FrankFischer](https://github.com/FrankFischer) on Wayland and with the in-process env var (falling back to `wgpu` on Linux if the driver reads it before `main()`).
- [ ] **Hang when toggling "Use system title bar" on Linux** ([#218](https://github.com/OlaProeis/Ferrite/issues/218)) — Switching `use_system_title_bar` on in Ubuntu triggered "Ferrite is not responding" and blocked relaunch for a while (likely live decoration toggling or stale single-instance lock after force-kill). Spotted by [@FrankFischer](https://github.com/FrankFischer) during #218 testing.
- [ ] **Stop repainting when nothing changed** — An untouched window still repaints about twice a second (`get_idle_repaint_interval`), and the caret blink does the same while the editor has focus. Auto-save, crash-recovery snapshots, git refresh, and background polls run from those frames, so each needs its own timed wake before the idle repaint can go.

#### Landed on `0.3.2-experimental`

- [x] **Open with system default** ([#142](https://github.com/OlaProeis/Ferrite/issues/142), [PR #205](https://github.com/OlaProeis/Ferrite/pull/205)) — Workspace file-tree context menu opens a file in the OS default app. Thanks [@SeanShaffer88](https://github.com/SeanShaffer88).
- [x] **Raw editor line height** ([PR #204](https://github.com/OlaProeis/Ferrite/pull/204)) — Spacing, caret, and selection use the font row height instead of a fixed 20px. Thanks [@AnneTheAgile](https://github.com/AnneTheAgile).
- [x] **Raw arrows, paging, and scrollbar** ([PR #203](https://github.com/OlaProeis/Ferrite/pull/203)) — Document-edge Up/Down, pixel paging that keeps the caret on screen, a two-line caret margin, and an always-visible scrollbar (Settings → Editor, on by default). Thanks [@AnneTheAgile](https://github.com/AnneTheAgile).
- [x] **Math preview** ([#191](https://github.com/OlaProeis/Ferrite/issues/191)) — `$...$` and `$$...$$` rasterize in Rendered and Split. The source stays LaTeX. Export does not typeset math. Palette, formula editing, and export typesetting stay on the v0.4.0 list.
- [ ] **`notify` 6.1.1 → 8.2.2** — Done on branch `notify-8`, not merged here. `RecommendedWatcher` with default features; poll interval only for the poll backend. Notify 9 is not included. See [`file-watcher-own-save.md`](docs/technical/files/file-watcher-own-save.md).
- [x] **YAML parser (`serde_norway` 0.9.42)** — Replaced abandoned `serde_yaml` 0.9 on branch `serde-norway`. Frontmatter properties keep file key order. Mermaid `title:` frontmatter and the YAML tree viewer use the same crate.
- [x] **Large-file memory (steps 1–3)** — One resident rope, no per-frame full-file copy, one allocator purge on open. Measured 2026-11-19: the 86 MB CSV sits at about 184 MB working set / 211 MB private about 10 seconds after launch (about 90 MB above an empty window). Not 1× the file. Detail under [Large-file memory](#large-file-memory).
- [x] **Fewer third-party crates (first slice)** — Removed `krilla-svg`, `poll-promise`, `palette`, `open`, `dirs`, `sys-locale`, `ctrlc`, `env_logger`, `clap`, and `font-kit`. `comrak` 0.22 keeps the parser with default features off. Preview, PDF, math, links, config paths, CLI flags, and the font picker behave as before. syntect/Oniguruma and `git2` stay. Detail under [Fewer third-party crates](#fewer-third-party-crates).

#### Dependency maintenance

One crate per branch, before the v0.3.2 tag. `serde_yaml` → `serde_norway` 0.9 is in this tree. `notify` 8.2.2 is on branch `notify-8` and is not merged here. `comrak` 1.0 is the remaining parser bump, in wave 2.

- [ ] **`notify` 6.1.1 → 8.2.2** — Done on branch `notify-8`, not merged here. Spec: [`notify-8-upgrade.md`](docs/ai-workflow/prompts/notify-8-upgrade.md).
- [x] **`serde_yaml` 0.9 → `serde_norway` 0.9** — Done on branch `serde-norway`. Spec: [`serde-yaml-replacement.md`](docs/ai-workflow/prompts/serde-yaml-replacement.md).
- [ ] **comrak 0.22.0 → 1.0** — Markdown parser. `1.0.0` was published 2026-11-17; let that release settle, then read the 1.0 changelog and bump it on its own branch. Cover preview, GFM tables, task lists, and the GitHub HTML subset. Do not combine it with the egui bump.

#### Fewer third-party crates

Shrinking the dependency tree stays a goal past this release. The first slice ships in **v0.3.2** (landed 2026-11-28 on `0.3.2-experimental`). A Windows build compiled about 541 crates before the cut. **PRD:** [`prd-dependency-cuts.md`](docs/ai-workflow/prds/prd-dependency-cuts.md). That PRD is done: the deletions plus `palette`, `font-kit`, `open`, `clap`, `env_logger`, `sys-locale`, `ctrlc`, and `dirs`. The open boxes below are the next cuts. Assessment: [`dependency-replacement-assessment.md`](docs/technical/planning/dependency-replacement-assessment.md). The shared crate repo is [`ferro-packs.md`](../FrameWork/docs/ferro-packs.md): `ferrowinbase` / `ferrowinui` stay Windows tray kits, and Ferrite does not move off egui until that UI has stopped moving.

- [x] **`krilla-svg` off the default build** — Nothing in `src/` calls it, and it still compiles `resvg` and `usvg`. PDF Phase 4 puts it back for vector Mermaid. See [`pdf-export.md`](docs/technical/viewers/pdf-export.md) and [`pdf-export-pipeline.md`](docs/technical/planning/pdf-export-pipeline.md).
- [x] **Delete `poll-promise`** — Optional, unused. `tokio` stays behind `async-workers`, which is off.
- [x] **`comrak` `default-features = false`** — Required so `clap` leaves the tree. Drops the CLI and comrak's private syntect edge. The parser and `SyntaxHighlighterAdapter` stay. Separate from the 1.0 bump.
- [ ] **syntect and two-face on fancy-regex** — Not in the PRD. After comrak stops forcing `regex-onig`, drop Oniguruma. Compare PowerShell and TypeScript highlighting before calling it done.
- [x] **Replace `palette`, `open`, `dirs`, `sys-locale`, `ctrlc`, `env_logger`, and `clap`** — In-tree helpers. `log` stays. Spec: [`prd-dependency-cuts.md`](docs/ai-workflow/prds/prd-dependency-cuts.md) §5.3–§5.9.
- [x] **Replace `font-kit`** — Family list plus family name → font bytes. Last task in the PRD. Spec: §5.10.
- [ ] **`git2` → `git` porcelain** — Not in the PRD. Only if removing `libgit2-sys` is worth the status edge cases. `src/vcs/git.rs` is the whole slice.

Extracting the editor and Mermaid crates does not shrink this tree. Those crates still sit on egui, and the editor still sits on ropey and harfrust. See the sections below.

#### Large-file memory
*Before this work (2026-11-12): Raw view of `test_md/very_large_test_data.csv` (82 MB) went from ~50 MB to ~370 MB working set. The file was stored as `Tab.content`, a full undo snapshot, and a rope. The old "80 MB file uses ~80 MB" claim stays withdrawn. The bar is about one rope (roughly +90–130 MB for that CSV), not 1× the file.*

- [x] **Step 1 — drop the extra raw copies** — Done. No full-buffer undo snapshot and no per-frame hash on large raw files. Undo records `EditOperation`s from the rope edit. The open frame does not `to_string()` the rope it just built. **PRD:** [`prd-v0.3.2-large-file-memory-step1.md`](docs/ai-workflow/prds/prd-v0.3.2-large-file-memory-step1.md).
- [x] **Step 2 — one resident rope** — Done 2026-11-19. `TextBuffer` is the document. A full `String` exists only for save, export, or an explicit copy, then it is dropped. **PRD:** [`prd-v0.3.2-large-file-memory-step2.md`](docs/ai-workflow/prds/prd-v0.3.2-large-file-memory-step2.md).
- [x] **Step 3 — keep the purge** — Done 2026-11-19. Large CSV, TSV, image, and PDF files skip the full-string fold and outline scans. The open path calls `purge_allocator_caches()` once after the first frame. Snippet checks read the caret line, so the next frames do not allocate the file again. Release, Windows, about 10 seconds after launch: **184 MB working set, 211 MB private** (outline panel on: **185 / 209**). Empty window about 97 / 121. About 90 MB of commit for the rope. Not 1× the file. **PRD:** [`prd-v0.3.2-large-file-memory-step3.md`](docs/ai-workflow/prds/prd-v0.3.2-large-file-memory-step3.md).

#### LSP Integration (All 4 Phases) — Drop the feature flag
*Deferred from v0.3.1: capacity reserved for Mermaid wave 2 and multi-window. Code remains in-tree behind the `lsp` feature flag. Target: **v0.3.2+**.*

- [ ] **Phase 1 fixes: Infrastructure & lifecycle** — Backpressure on channels, clear diagnostics on workspace switch, cap transport frame size, join reader threads on shutdown.
- [ ] **Phase 1 fix: Incremental document sync** — `TextDocumentSyncKind::Incremental` instead of full-document `didChange`.
- [ ] **Phase 2 fix: Diagnostics panel** — Problems panel with click-to-navigate; UTF-16→char column conversion for squiggles.
- [ ] **Phase 2 fix: Memory** — Stop per-frame diagnostic cloning; bounded event channels; `DiagnosticMap` cleanup on workspace switch.
- [ ] **Phase 3: Hover & Go to Definition** — Hover with configurable delay; F12 / Ctrl+Click go-to-def.
- [ ] **Phase 4: Autocomplete** — Completion popup (Ctrl+Space), debounced, cancellable requests.
- [ ] **Settings** — Per-language server path override; all processing local.
- [ ] **Drop `lsp` Cargo feature flag** — Default feature once Phases 1–2 are field-tested.

#### FerriteEditor Crate Extraction
*Deferred from v0.3.1 to avoid colliding with LSP integration and multi-window refactors. Raw / split-left editing uses `src/editor/ferrite/` (~14k lines); undo stays on app `Tab`. **Blocked on step 2 above** so the crate does not ship the two-buffer split.*

- [ ] **Cargo workspace** — New `ferrite-editor/` crate (path dep in Ferrite); move `src/editor/ferrite/` + minimal `EditorWidget` glue; keep Ferrite app as integration layer.
- [ ] **Decouple app types** — Trait or builder hooks for: font family / shaping bytes, syntax highlighting (syntect), fold state, theme colors; optional `lsp` feature for diagnostic squiggles.
- [ ] **Public API** — `FerriteEditor`, `TextBuffer`, `ViewState`, `LineCache`, `EditHistory` types; `ui()` entry point; feature flags (`vim`, `lsp`, `syntax`).
- [ ] **Examples & docs** — `examples/minimal.rs` (basic egui app); crate README + link from [`docs/technical/editor/architecture.md`](docs/technical/editor/architecture.md).
- [ ] **Regression pass** — Large files, word wrap, multi-cursor, IME/CJK/complex script, find/replace, code folding, bracket matching.

*Out of scope:* rendered WYSIWYG crate, headless/non-egui backends (see v0.4.0 long-term). Replacing ropey, egui, or harfrust is also out of scope: the extracted crate depends on them. See [`dependency-replacement-assessment.md`](docs/technical/planning/dependency-replacement-assessment.md) and [`ferro-packs.md`](../FrameWork/docs/ferro-packs.md).

#### Mermaid Crate Extraction
*Moving `src/markdown/mermaid/` into FrameWork does not drop egui or `blake3`. The dependency audit is [`dependency-replacement-assessment.md`](docs/technical/planning/dependency-replacement-assessment.md).*

- [ ] **Standalone crate** - Backend-agnostic architecture with SVG, PNG, and egui outputs.
- [ ] **Public API** - `parse()`, `layout()`, `render()` pipeline.
- [ ] **SVG export** - Generate valid SVG files from diagrams.
- [ ] **PNG export** - Rasterize via `resvg`.
- [ ] **WASM compatibility** - SVG backend usable in browsers.

#### Mermaid Improvements — Tail (mmdr-unlocked diagram types)
*Conditional on the v0.3.1 mmdr evaluation succeeding.*
- [ ] **New diagram types** (subset of: Sankey, Kanban, Quadrant, XY Chart, C4, Block, Architecture, Requirement, ZenUML, Packet, Radar, Treemap) — pick the most user-requested.

#### HTML Rendering — GitHub Parity (Phase 3)
- [ ] **Phase 3 – Advanced** - Nested HTML, HTML tables.

#### Additional Format Support

##### XML Tree Viewer
- [ ] **XML file support** - Open `.xml` files with syntax highlighting.
- [ ] **Tree view** - Reuse JSON/YAML tree viewer for hierarchical XML display.
- [ ] **Attribute display** - Show element attributes in tree nodes.

##### Configuration Files
- [ ] **INI / CONF / CFG support** - Parse and display `.ini`, `.conf`, `.cfg` files.
- [ ] **Java properties files** - Support for `.properties` files.
- [ ] **ENV files** - `.env` file support with optional secret masking.

##### Log File Viewing
- [ ] **Log file detection** - Recognize `.log` files and common log formats.
- [ ] **Level highlighting** - Color-code `ERROR`, `WARN`, `INFO`, `DEBUG`.
- [ ] **Timestamp recognition** - Highlight ISO timestamps and common date formats.

---

### v0.4.0 - Math, Complex Scripts, Office Documents

**Theme:** Three of the hardest text-rendering problems, taken seriously: native LaTeX math, full RTL/BiDi support, and "page-less" Office document viewing.

#### Math Rendering Engine
*Plan: parse via [`pulldown-latex`](https://crates.io/crates/pulldown-latex) (LaTeX → MathML, ~95% KaTeX-compatible, actively maintained); build the MathML→egui layout/render layer ourselves. Avoids reinventing the parser — lets us focus on TeX-style box layout and glyph metrics. See `docs/math-support-plan.md` for details.*

- [ ] **LaTeX parser integration** - Adopt `pulldown-latex` (or evaluate [`math-core`](https://github.com/tmke8/math-core)) for `$...$` inline and `$$...$$` display math.
- [ ] **MathML → egui layout engine** - TeX-style box model (fractions, radicals, scripts, large operators).
- [ ] **Math fonts** - Embedded glyph subset (Latin Modern Math or STIX) for consistent rendering.
- [ ] **egui integration** - Render in preview and split views; pick up math automatically in PDF/HTML export.

**Supported LaTeX (Target)**
- [ ] Fractions, subscripts/superscripts, Greek letters
- [ ] Operators (`\sum`, `\int`, `\prod`, `\lim`)
- [ ] Roots, delimiters, matrices
- [ ] Font styles (`\mathbf`, `\mathit`, `\mathrm`)

**WYSIWYG Features**
- [ ] Inline math preview while typing
- [ ] Click-to-edit rendered math
- [ ] Symbol palette

#### Unicode & Complex Script Support — Phase 3 & 4: RTL, BiDi, WYSIWYG
*Depends on: Phase 2 text shaping from v0.2.8. Full RTL+BiDi is one of the hardest problems in text editing; pairing it with the v0.4.0 "complex documents done right" theme rather than rushing it into v0.3.x.*

**Phase 3: Right-to-Left Layout & Bidirectional Text**
- [ ] **RTL text layout in FerriteEditor** - Render Arabic, Hebrew, and other RTL scripts right-to-left within lines. Shaped glyph runs are placed from the right edge; line alignment respects detected paragraph direction.
- [ ] **Unicode BiDi algorithm** - Implement the Unicode Bidirectional Algorithm (UAX #9) via the `unicode-bidi` crate for mixed-direction text (e.g., English embedded in Arabic). Resolves embedding levels, reorders glyph runs per line, and handles directional isolates/overrides.
- [ ] **RTL cursor navigation** - Arrow keys move in visual order (left arrow moves left visually, regardless of text direction). Home/End respect paragraph direction. Selection handles disjoint byte ranges in BiDi text.
- [ ] **RTL selection rendering** - Selection highlighting for BiDi text may produce multiple visual rectangles per logical selection range. Click-to-position respects visual glyph boundaries.
- [ ] **RTL line wrapping** - Word wrap respects script direction. Break opportunities follow UAX #14 (Unicode Line Breaking Algorithm) for correct behavior with Arabic, Hebrew, Thai, and other scripts.

**Phase 4: WYSIWYG & UI Chrome**
- [ ] **Shaped text in WYSIWYG editor** - Integrate text shaping into the rendered markdown view (`markdown/editor.rs`). RichText labels use shaped runs for correct Arabic/Bengali rendering in headings, paragraphs, lists, and tables.
- [ ] **Shaped text in Mermaid diagrams** - Update `TextMeasurer` to use shaped advance widths so diagram node labels render complex scripts correctly.
- [ ] **UI label shaping** - If egui has native shaping by this point (via Parley or direct HarfRust integration), adopt it. Otherwise, provide a shaping wrapper for critical UI surfaces (file tree, outline panel, status bar) where non-Latin file/heading names appear.

#### Office Document Support (Read‑Only)
**DOCX**
- [ ] Page-less rendering, text & tables, images
- [ ] Export DOCX → Markdown (lossy, with warnings)

**XLSX**
- [ ] Sheet selector, table rendering
- [ ] Basic number/date formatting
- [ ] Lazy loading for large sheets

**OpenDocument**
- [ ] ODT / ODS viewing with shared renderers

*FerriteEditor crate extraction is **v0.3.2** — see [FerriteEditor Crate Extraction](#ferriteeditor-crate-extraction).*

---

## Future & Long-Term Vision

### True WYSIWYG Markdown Editor (Source-Backed Document Model)
*Complete rewrite of rendered-mode editing — **not** an incremental change to the current `RenderedEditSession`. Target **v0.4.0+**, composing with the FerriteEditor crate (v0.3.2) and the v0.4.0 RTL/BiDi/shaping work.* **PRD:** [`docs/ai-workflow/prds/prd-true-wysiwyg-editor.md`](docs/ai-workflow/prds/prd-true-wysiwyg-editor.md).

The current rendered view is a block compiler (one egui widget per block, one active block at a time), which makes cross-block selection and marker-hidden editing **structurally impossible**, not patchable. The target is the **Typora / MarkText model** adapted to Rust + egui: markdown stays the canonical, exactly round-tripped source, while a **source-backed document model** renders true WYSIWYG with markers hidden and blocks edited inline.

- [ ] **De-risking spike (go/no-go)** — Prove hidden-marker inline edit, cross-paragraph selection + copy, and one atomic block embed before committing.
- [ ] **Projection core** — Source-backed model + bidirectional visible↔source position map; read-only styled render with markers hidden; **cross-block selection + copy**.
- [ ] **Inline text editing** — Edits in projection space → incremental source patcher (exact round-trip); caret affinity model; undo integration.
- [ ] **Formatting + structural edits** — Toolbar/shortcut bold/italic/code/link with hidden markers; literal-marker input; Enter/Backspace/Tab structural semantics via `ast_ops`.
- [ ] **Inline block embeds** — Tables, code (syntax + Run), mermaid, images, video as in-flow atomic embeds with inner edit on entry.
- [ ] **Parity & polish** — Split-view parity, large-file culling, complex-script/RTL composition; retire the old per-block rendered path.

*Locked product decisions:* markers **always hidden** (Typora style), block elements **inline-editable**, markdown round-trip **exact**. *Key risk:* egui is a constraint here (paint/input handled directly in FerriteEditor); feature-flagged until parity is proven. Reuses FerriteEditor's rope/selection/undo/shaping; new layers are the projection map, concealment rendering, and the block-embed protocol.

### Linux Portable Packaging ([#146](https://github.com/OlaProeis/Ferrite/issues/146))
*Low priority.* Current GitHub releases (`.tar.gz`, `.deb`, `.rpm`) are built on Ubuntu 22.04 and require a matching host **glibc** — they fail on older distros (e.g. Debian 10), **musl** systems (Void), and some non-FHS setups. A fully **static** binary is not realistic for a GUI app (font rendering, OpenGL/glow, GTK dialogs, wry WebView).

- [ ] **Flathub (Flatpak)** — Primary long-term answer for “runs on most Linux setups”; see [`docs/linux-package-distribution-plan.md`](docs/linux-package-distribution-plan.md).
- [ ] **AnyLinux AppImage** — Evaluate [Anylinux-AppImages](https://github.com/pkgforge-dev/Anylinux-AppImages) / [sharun](https://github.com/VHSgunzo/sharun) (`quick-sharun.sh`): bundle glibc, dynamic linker, and all runtime libs (including `dlopen` deps) into a truly portable AppImage. Suggested by [#146](https://github.com/OlaProeis/Ferrite/issues/146) reporter; spike on Arch + test on Debian 10 / Void / NixOS. **Risk:** wry/webkit2gtk for YouTube embeds; expect larger artifact (~40–100+ MB). Not shipped today — `docs/building.md` AppImage recipe uses the older partial-bundle approach and CI does not build AppImage yet.
- [ ] **Older glibc rebuild** — Optional fallback (e.g. build on Ubuntu 18.04 for libc 2.27); partial fix only — does not cover musl/NixOS.

Until then: build from source ([`docs/building.md`](docs/building.md)) or Nix flake ([`flake.nix`](flake.nix)).

### Core Improvements
- [ ] **Persistent undo history** - Disk-backed, diff-based history.
- [ ] **Memory-mapped I/O** ([#19](https://github.com/OlaProeis/Ferrite/issues/19)) - GB-scale files.
- [ ] **TODO list UX** - Smarter cursor behavior in task lists.
- [ ] **Spell checking** - Custom dictionaries.
- [ ] **Custom themes** - Import/export.
- [ ] **Virtual/ghost text** - AI suggestions.
- [ ] **Column/box selection** - Rectangular selection.
- [ ] **Accessibility** - Full keyboard navigation for all menu items, screen reader support.

### Additional Document Formats (Candidates)
- [ ] **PDF viewing (read-only)** - Page-by-page PDF rendering via native library bindings (PDFium or MuPDF). Requires shipping platform-specific native libraries (~20MB per platform). Complex cross-compilation. Low priority — OS viewers handle this well.
- [ ] **Jupyter Notebooks (.ipynb)** - Read-only viewing of cells and outputs.
- [ ] **EPUB** - Page-less e-book reading with TOC and position memory.
- [ ] **LaTeX source (.tex)** - Syntax highlighting, math preview, outline.
- [ ] **Alternative Markup Languages** ([#21](https://github.com/OlaProeis/Ferrite/issues/21))
  - reStructuredText, Org-mode, AsciiDoc, Zim-Wiki
  - Auto-detection by extension/content

### Plugin System
- [ ] Plugin API & extension points
- [ ] Scripting (Lua / WASM / Rhai)
- [ ] Community plugin distribution

### Headless Editor Library
- [ ] Framework-agnostic core extraction
- [ ] Abstract rendering backends (egui, wgpu, SVG)
- [ ] Advanced text layout integration (HarfRust/skrifa, with Parley as future option)

**Note:** These are ideas under consideration.

---

## Recently Completed ✅

### v0.3.0 (May 22, 2026) — platform, export, run, diagrams
See **[0.3.0]** in [CHANGELOG.md](CHANGELOG.md) for the full user-facing list. Highlights:
- **eframe / egui 0.34.2** platform bump (Tasks 57–58, **89**; 0.31 → 0.34; **MSRV Rust 1.92**; skrifa text backend, Popup/Tooltip APIs, HarfRust validation; Windows 0.34 delta regression complete). See [`eframe-egui-034-upgrade.md`](docs/technical/platform/eframe-egui-034-upgrade.md).
- **Zero `cargo build` warnings** (Tasks 90–93: ~268 → 0).
- **PDF export** (krilla; `krilla-svg` shipped here and leaves in v0.3.2) and **print preview** (temp PDF → viewer tab).
- **Themed HTML export** with options dialog and Mermaid as SVG.
- **Executable fenced code blocks** — Run, shell/Python, ANSI output, timeout + Stop, first-run consent, Settings (opt-in).
- **Quick note workflow** (on by default; quit without save dialog, tab close still prompts when modified) and **Spanish** UI language.
- **Mermaid first wave** — insert templates, F1 syntax help, inline validation, flowchart shapes/style, state fork/join + history.
- **Mermaid FC-83a ([#83](https://github.com/OlaProeis/Ferrite/issues/83))** — flowchart obstacle routing, back-edge side channels, parallel lanes, inner `E → B` path, branch-parent snap, TD/BT horizontal alignment fix (no left-gap / right-shift in wide containers); docs [`flowchart-edge-obstacle-routing.md`](docs/technical/mermaid/flowchart-edge-obstacle-routing.md), [`flowchart-layout-algorithm.md`](docs/technical/mermaid/flowchart-layout-algorithm.md). **Still open:** FC-83b Font Awesome labels, `linkStyle interpolate basis` curves (parity matrix).
- **Rendered edit session (Tasks 94–105)** — `RenderedEditSession` coordinator, `source_epoch` stable widget ids, one-click block switching (headings / paragraphs / lists / formatted / tables), split-view parity, block-commit undo; legacy `rendered_focus` removed. Docs: [`rendered-edit-session.md`](docs/technical/markdown/rendered-edit-session.md); QA: RS-1…RS-7 in [`v0.3.0-regression-matrix.md`](docs/technical/platform/v0.3.0-regression-matrix.md) §3.12.
- **Split-view scroll sync** — minimap footer **Sync** / **2-way**, content anchors, mode-toggle (Ctrl+E) preservation; docs [`sync-scrolling.md`](docs/technical/sync-scrolling.md).
- **Ferrite accent color** (Settings + Welcome) and **Productivity Hub** UI polish (dock/resize/scrollbar, snappy detached window).
- **Search in Files** — fixed-height panel; no content-driven vertical growth.
- **Workspace file index** — Ctrl+P and Ctrl+Shift+F search all files under the open folder (background walk + progress on large trees); see [`workspace-file-index.md`](docs/technical/files/workspace-file-index.md).
- **Phosphor Icons** (`egui-phosphor` **0.12.0**) — unified icon font across app chrome, preview widgets, and data viewers; locale strings deduplicated where icons are rendered in code.
- **Ribbon toolbar** — always icon-only (collapse toggle and section labels removed).
- **Undo granularity (raw mode)** — per-keystroke Ctrl+Z steps (500 ms merge removed); rendered mode one undo step per block commit (Task 103).
- **CSV rendered view** — pixel-width cell truncation so long values stay inside fixed columns (v0.3.0 fix).
- **Notable fixes:** smart-paste UTF-8 `is_url` panic (I-3), consecutive fenced blocks ([#129](https://github.com/OlaProeis/Ferrite/issues/129)), empty table cell hit-testing ([#131](https://github.com/OlaProeis/Ferrite/issues/131)), rendered WYSIWYG double-click / stuck edit (Tasks 94–105), table cell focus after typing (session model), **split 2-way sync bottom jump** (rendered→raw top/bottom delivery path), **task list checkbox scroll jump** (structure-preserving viewport culling), frontmatter panel stale on tab switch, export menu double icons, outline panel tab hit-testing, crash recovery + cold-start file open, **hardened session recovery** (Task 106 — identity gating + non-blocking conflict banner closes cross-tab data-loss hazard), **disk-hash anchoring across recovery cycles** (Task 106.6 — restored tabs anchor `original_content` to disk so the second restore no longer reverts to pre-first-edit), **workspace file index** (Ctrl+P / search in collapsed folders), quick file switcher (Ctrl+P) token/recent-file search, quick note save prompt on untitled tab close, per-document view mode restore on reopen, document nav buttons above modal overlays, status-bar Help vs resize corner (I-1), terminal CJK paste/input local-echo with spawn-time UTF-8 init (I-2), Search in Files / detached Productivity Hub panel growth & resize snap, multi-cursor copy/cut, CSV rendered view cell overflow, Mermaid flowchart horizontal alignment (FC-83a), Intel macOS font picker ([#133](https://github.com/OlaProeis/Ferrite/issues/133)), macOS Gatekeeper doc path ([#130](https://github.com/OlaProeis/Ferrite/issues/130)). Full list: [CHANGELOG.md](CHANGELOG.md) § 0.3.0 Fixed.

### v0.2.9 (Apr 2026) - Hotfix Release
Hotfix for four critical v0.2.8 regressions. No new features.
- **Crash in Split / Rendered view on empty documents** ([#127](https://github.com/OlaProeis/Ferrite/issues/127)) — viewport-culling bootstrap indexed `doc.root.children[0]` when `block_count == 0`. Fixed with a half-open render range.
- **No unsaved-changes indicator (`*`) and no save prompt on close, causing silent data loss** — raw-mode edits bypassed `content_version`, so `is_modified()` stayed cached at `false`. `content_version` bumps centralized in `record_edit_from_snapshot()` / `set_content()`.
- **Undo / redo reporting "Nothing to undo" after typing** — FerriteEditor's internal edits were never diffed into `tab.edit_history`, which is the stack Ctrl+Z / Ctrl+Y read. Fixed by snapshotting pre-edit content and recording ops per dirty frame.
- **Selection invisible in Light mode** ([#121](https://github.com/OlaProeis/Ferrite/issues/121)) — 40% alpha made the pale light-theme selection blend into the panel. Alpha reduction is now dark-mode-only.
- **Document side panel tab labels overlapping at default width** — raised default outline panel width from 200 → 300 px, minimum from 120 → 260 px; existing users auto-migrated by settings validator.

### v0.2.8 (Apr 2026) - Performance, Text Shaping, LSP Integration & Viewers
Command Palette (Alt+Space) with fuzzy search across all actions. LSP integration (Phases 1-2): inline diagnostics, server lifecycle, status bar, on-demand startup. HarfRust text shaping for Arabic, Bengali, Devanagari, and other complex scripts. Image viewer tabs (PNG/JPEG/GIF/WebP/BMP) and PDF viewer tabs (hayro, pure Rust). Major rendered view performance overhaul: AST caching, viewport culling, block height cache, lazy estimation. Per-frame O(N) elimination for large files. Background file loading for 5MB+ files. Strict line breaks (Obsidian model). Middle-click to close tabs. CSV/TreeViewer/central panel per-frame allocation fixes. Table cell rich text rendering with click-to-edit (bold, italic, strikethrough, code, nesting). 13 bug fixes including macOS .md file association (#102), Windows IME positioning (#103), custom font crash on Linux (#114), Linux Cinnamon dialog detection (#116), table inline formatting preservation and rendering (#117), terminal CJK rendering (#110), Windows 11 borderless offset (#112), and more.

### v0.2.7 (Mar 2026) - Performance, Features & Polish
Wikilinks & backlinks, Vim mode, welcome view, GitHub-style callouts, check for updates, Ctrl+Scroll Wheel zoom, keep text selected after formatting, lazy CSV parsing, large file detection, single-instance protocol, MSI installer overhaul with optional file associations, PortableApps.com Format packaging with automated CI build, Nix/NixOS flake support, German and Japanese localization, Unicode complex script font loading (Phase 1: 11 script families, 22 Unicode ranges), complex script font preferences UI (Settings → Additional Scripts), visual frontmatter editor, format toolbar moved to editor bottom, side panel toggle strip, Linux file dialog error handling with portal failure detection, flowchart modular refactoring, window control redesign, macOS .app bundle CI, task list checkbox rendering, word-wrap scroll correctness & performance fixes, preview list item wrapping fix, false setext heading fix, IME backspace fix (#91), binary file crash fix, rendered mode copy spacing fix, 20+ bug fixes including light mode visibility, scrollbar accuracy, and crash on large selection delete.

### v0.2.6.1 (Released Feb 2026) - Terminal, Productivity Hub & Refactoring
**First code-signed release.** Integrated Terminal Workspace and Productivity Hub contributed by [@wolverin0](https://github.com/wolverin0) ([PR #74](https://github.com/OlaProeis/Ferrite/pull/74)) — the first major community contribution. Major app.rs refactoring into ~15 modules. 8+ bug fixes.

### v0.2.6 (Released Jan 2026) - Custom Text Editor
**The critical rewrite.** Replaced the default egui editor with a custom-built virtual scrolling editor engine.

* **Memory Fixed:**
* **Virtual Scrolling:** Only renders visible lines; massive performance boost.
* **Code Folding:** Visual collapse for code regions.
* **Editor Polish:** Word wrap, bracket matching, undo/redo, search highlights.

### Prior Releases
* **v0.2.5.x:** Syntax themes, Code signing prep, Multi-encoding support, Memory optimizations.
* **v0.2.5:** Mermaid modular refactor, CSV viewer, Semantic minimap.
* **v0.2.0:** Split view, Native Mermaid rendering.

> For detailed logs of all previous versions, see [CHANGELOG.md](CHANGELOG.md).
