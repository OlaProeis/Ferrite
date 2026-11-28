# Ferrite — Large-file memory, step 3 (PRD)

> **Status:** Implemented 2026-11-19. Release, default features, Windows mimalloc. `test_md/very_large_test_data.csv` (86,169,227 bytes), sampled about 10 seconds after launch. Raw: 184 MB working set, 211 MB private. Outline panel on: 185 MB working set, 209 MB private. Empty window, no document: about 97 MB working set, 121 MB private. Settled cost is about 90 MB of commit (one rope). Not 1× the file. The number taken on the purge line (~168 / 197) is not the steady state; a per-frame full-file snippet copy was putting the commit back near 400 MB until that check was limited to the caret line. Section 5.4 was not needed.
> **Version target:** v0.3.2, after step 2.
> **Consumers:** Human review, then one implementation session.
> **Depends on:** [`prd-v0.3.2-large-file-memory-step2.md`](prd-v0.3.2-large-file-memory-step2.md). The rope is already the only resident copy. This PRD does not change that layout.
> **Hard constraint:** After the first frame of a large open settles, commit size is the idle process plus one rope. A full-file `String` or `Vec<u8>` may exist only while a single call is on the stack, and the allocator must return it before the next frame.

## 1. Overview

Step 2 removed `Tab.content`. Before this change, opening the 86 MB CSV moved Ferrite from about **50 MB** to about **400 MB** in Task Manager. That number matched the open peak, not the rope. The measured settled size is in the status line.

`Tab::with_file_bytes` holds three buffers at once: the `Vec<u8>` from `fs::read`, the decoded `String`, and the rope from `Rope::from_str`. It then drops the string and, for a large file, the bytes. The first Raw or Split frame allocates the file again. `FoldState::new` starts dirty, folding is on by default, and both raw panes call `Tab::update_folds`, which `with_text`s the whole rope. `detect_fold_regions` collects every line and then does nothing for CSV/TSV. If the outline panel is on, `update_outline_if_needed` materializes the file again, and a CSV is scanned as markdown, which materializes it a second time for `DocumentStats`.

Those strings are not stored on the tab. mimalloc (default `high-perf-alloc` on Windows) keeps the freed arenas mapped. `purge_allocator_caches()` (`mi_collect(true)`) runs only when a tab is closed, so Task Manager stays at the high-water mark.

A separate probe on 2026-11-19 (ropey 1.6.1, mimalloc 0.1, Windows, 80 MB of short lines) measured the rope itself at about **95 MB** commit after the temporary buffers were dropped. Peak with bytes + string + rope was about **265 MB** commit. Dropping the two buffers returned that, down to about **95 MB**, before `mi_collect`. The full app does not show that drop. This PRD makes the settled process match the probe.

**Honest budget.** Same band as step 2: idle plus about **100–130 MB** for the 86,169,227-byte CSV (500,001 lines, ~170 bytes each). A settled commit near 400 MB fails. The rope is not 4× the file.

### Why this shape

| Choice | Decision |
|--------|----------|
| What to free | The decode `Vec<u8>`, the decode `String`, and every first-frame full-file `String` (folds, outline, stats). |
| How it shows up in Task Manager | One call to the existing `purge_allocator_caches()` after those temps are dead. Not every frame. |
| Folds on a large CSV/TSV | Mark clean and return. Do not read the rope. |
| Folds and outline on a large markdown file | Walk rope lines. Do not call `materialize_full_string` / `with_text` / `materialize_text`. |
| Small files | Keep today's `with_text` fold scan and markdown outline. |
| Threshold | Existing `LARGE_FILE_THRESHOLD` (1_000_000 bytes). Do not add another cutoff. |

## 2. Goals

- Opening `test_md/very_large_test_data.csv` in Raw, then letting the first frame finish, leaves commit size at idle plus about 100–130 MB.
- The same budget holds with the outline panel enabled.
- `update_folds` on a large CSV/TSV does not bump `full_string_materializations`.
- `update_outline_if_needed` on a large CSV/TSV does not bump it either.
- A small markdown file still folds headings, code fences, and lists, and the outline still lists headings.
- A large markdown file still folds and still builds an outline, from rope lines, without a full-file `String`.
- Save, undo, encoding, and the CSV row index behave as they do after step 2.

## 3. Non-goals

- **A new text data structure.** Stay on ropey. No mmap, no gap buffer.
- **Rebuilding the open decoder around chunked `RopeBuilder` appends** unless the purge below leaves commit size outside the band. The transient peak inside `with_file_bytes` (bytes and decoded string alive together with the rope) may still happen. It must not be the settled number.
- **Uniform-height mode, the galley cache, or the 1 MB feature cuts** (minimap off, syntax off above 10 MB, auto-close off). Those stay.
- **Purging on every frame, on every keystroke, or on small files.** `mi_collect(true)` is expensive.
- **Promising 1.00× RAM.**

## 4. Current state (after step 2)

- `Tab.document: TextBuffer` is the resident document. `document_from_decoded` builds the rope and `drop`s the decoded `String`. Large files store `original_bytes` as an empty `Vec`.
- `TextBuffer::share` is an `Arc` clone of the ropey root. The raw editor does not keep a second copy of the bytes.
- `FoldState::new` sets `dirty: true`. `central_panel` calls `update_folds` from the Raw pane and from the Split raw pane whenever `folding_enabled && tab.folds_dirty()`. Default settings enable folding.
- `Tab::update_folds` always `with_text`s, and `detect_fold_regions` always `content.lines().collect()`s before the file-type match. CSV, TSV, Image, and PDF produce no regions.
- Outline is off by default. When it is on, `FerriteApp::update_outline_if_needed` calls `extract_outline_for_file(&tab.materialize_text(), ...)`. CSV is not a structured type, so `extract_outline` runs, builds a `Vec<usize>` of every line offset, and the result is `OutlineType::Markdown`, which materializes the file again for `DocumentStats::from_text`.
- `purge_allocator_caches` is only called from the tab-close path in `src/app/mod.rs`.

## 5. Functional requirements

### 5.1 No full-file string for large-file folds

**Problem.** The first raw frame of an 86 MB CSV allocates another ~86 MB `String` and a 500,001-entry line list, then discards both.

**Behavior.**

- For `FileType::Csv`, `Tsv`, `Image`, and `Pdf` at or above `LARGE_FILE_THRESHOLD`, `update_folds` marks the fold state clean and returns without `with_text`.
- For markdown, JSON, YAML, TOML, and unknown files at or above the threshold, fold detection reads `TextBuffer::line` (or an equivalent rope line walk). It does not call `materialize_full_string`. It does not collect `Vec<&str>` that keeps a document `String` alive.
- Collapsed regions are still restored by start line, as `update_folds` does today.
- Files under the threshold keep `detect_fold_regions(&str)`.
- Both call sites in `src/app/central_panel.rs` (Raw and Split) go through this path. Do not special-case only one pane.

### 5.2 No full-file string for large-file outline and stats

**Problem.** With the outline panel open, a CSV is parsed as markdown and materialized twice.

**Behavior.**

- `update_outline_if_needed` does not call `materialize_text` when the active tab is a large file.
- A large CSV/TSV gets an empty outline (or a non-markdown outline that does not scan the body) and does not run `DocumentStats::from_text` on a full copy. Word and line counts in the status bar already come from `TextStats::from_buffer`, which walks chunks. Leave that path alone.
- A large markdown file's outline walks rope lines for headings and the same block kinds `extract_outline` already records. It does not build `line_offsets` by scanning a materialized `String`.
- Small files keep `extract_outline_for_file(&str)`.

### 5.3 One purge after the large open settles

**Problem.** Freed ~80 MB arenas stay in the mimalloc working set because nothing calls `mi_collect` after open.

**Behavior.**

- After a large file has been inserted into the tab strip and the first frame's fold and outline work has finished, call `purge_allocator_caches()` once for that open.
- Do not call it on later frames of the same document, and do not call it for files under `LARGE_FILE_THRESHOLD`.
- Use the existing helper in `src/main.rs`. Do not add a second allocator API.
- Unix jemalloc may no-op that helper. That is fine. The Windows mimalloc path is the one that must decommit.

### 5.4 If the purge is not enough

**Behavior.**

- Re-measure commit size after 5.1–5.3. If it is still above the band, change `with_file_bytes` / `document_from_decoded` so the file `Vec<u8>` is dropped before `Rope::from_str` runs (decode, build the rope, drop the string, and do not keep the bytes alive across the rope build). Then purge once more, after that function returns.
- Do not start a chunked decoder unless that still leaves commit size outside the band.

## 6. Acceptance

Release build, default features (mimalloc on Windows). Record **commit size** (the private / pagefile number from `get_memory_usage_mb`, or Task Manager's commit column). Working set alone is not the pass/fail number. Let the first frame finish, then read the number. Do not read it mid-`fs::read`.

| Check | Pass |
|-------|------|
| Idle, no file | Record it. About 50 MB is the current baseline. |
| Open the 86 MB CSV in Raw, do not type | Commit size is idle plus about 100–130 MB. Near 400 MB fails. |
| Same open with the outline panel enabled | Same band. |
| Small markdown note, folding and outline on | Heading, code-fence, and list folds still appear. Outline still lists headings. |
| Large markdown note (over 1 MB, not the CSV) | Open does not allocate a full-file `String` for folds or outline. A heading fold still works. |
| Type, Ctrl+Z, save on the CSV | Unchanged from step 2. |
| CSV rendered grid | Row index and scroll still work. Commit size stays in the band (the index is a `Vec<u64>`, a few MB for 500,001 rows). |

## 7. Tests

- Large CSV tab: `update_folds` leaves `full_string_materializations` unchanged and leaves fold regions empty.
- Large CSV tab: `update_outline_if_needed` leaves `full_string_materializations` unchanged.
- Small markdown fixture: `update_folds` with headings enabled still records a heading region. Existing fold tests stay green.
- A large markdown buffer (built in the test, not the 86 MB file) produces a heading outline entry without bumping `full_string_materializations`.
- Do not assert process RSS or commit size in CI.

## 8. Docs

When the release-build commit size is measured, put that delta in [`architecture.md`](../../technical/editor/architecture.md) and in the memory row of [`ferrite-editor.md`](../../technical/editor/ferrite-editor.md). Say the settled cost is about one rope, and that the open path purges the decode buffers. Do not claim 1.00× the file size. Step 2's status line should point here until that measurement exists.
