# Ferrite — Task Board (PRD)

> **Status:** Feature PRD. Not scheduled. v0.3.2 is already committed to other work (`ROADMAP.md`).
> **Consumers:** Human review, then a cyclopsctl task queue once a release slot exists.
> **What this is:** The tasks already in the Productivity Hub, shown as three columns you can drag between.

## 1. Overview

The Hub task list is one scrolling list with a checkbox, a priority mark, and up/down arrows. This feature adds a **board**: the same tasks, in three columns.

| Column | Meaning | Line in the file |
|--------|---------|------------------|
| **To do** | Not started | `- [ ] Buy milk` |
| **Doing** | In progress | `- [ ] Write the notes` |
| **Done** | Finished | `- [x] File the receipt` |

Dragging a card from **To do** to **Done** moves that line under the Done heading and changes `[ ]` to `[x]`. Dragging it back unchecks the box. The Hub list and the board show the same tasks. Adding, checking, or deleting in one place shows up in the other.

The sidebar is too narrow for three columns (the Hub tab sits in a panel whose minimum width is 260 px, and the task card already shares that space with the Pomodoro timer and quick notes). The list stays in the Hub. A **Board** button opens the columns in the main area, as their own tab, the same kind of tab Settings uses.

The saved copy is a markdown file, `<workspace>/.ferrite/tasks.md`. Today's `<workspace>/.ferrite/tasks.json` is imported once so existing tasks are not lost.

### Decisions

| Choice | Decision |
|--------|----------|
| Whose tasks | The Hub tasks for the open workspace. One board per workspace. |
| Columns | Three, fixed: To do, Doing, Done. |
| Saved as | `.ferrite/tasks.md`. Headings are the columns. A task is one checklist line. |
| Old `tasks.json` | Read once, when `tasks.md` does not exist yet. Then renamed to `tasks.json.imported` and not read again. |
| Checkbox | Done lines are `[x]`. To do and Doing lines are `[ ]`. The column wins. The next save rewrites the checkbox to match. |
| Where the board draws | A special tab in the editor area. The Hub keeps the list. |
| Priority | Unchanged. `!` and `!!` stay on the card. They are not columns. |
| Notes in other files | A checklist inside a normal note stays a checklist. Opening *that* note as a board is a later feature. |

---

## 2. Goals

- From the Hub task card, the user can open a board of the workspace tasks.
- The board has three columns. Each task is a card in one column.
- The user can drag a card to another column, or to a new position in the same column.
- Dropping a card on Done checks it. Dropping it on To do or Doing unchecks it.
- Checking a box in the Hub list moves that task to Done. Unchecking a Done task moves it to To do.
- New tasks land at the bottom of To do, except when the add box is given a line that is already checked (`- [x] …`), which lands in Done.
- The Hub list and the board update together, because they share one task list in memory.
- With a workspace open, changes are written to `.ferrite/tasks.md`.
- Existing `tasks.json` tasks appear on the board after the one-time import: checked tasks in Done, unchecked tasks in To do, order and priority kept.
- With no workspace open, the board still shows the in-memory tasks, and nothing is written to disk. The existing yellow banner stays.

## 3. Non-goals

- **No custom columns, no renaming columns, no extra columns.** Three names are enough for this version.
- **No dates, assignees, tags, colors, or comments** on a card.
- **No board per note.** Checklists inside ordinary markdown files are not cards. That can be a follow-up once this board is in use. The file format below is the one that follow-up should reuse.
- **No change to Pomodoro or Quick Notes.**
- **No editor undo for a card drag.** Ctrl+Z still undoes edits in the document tab. A card move is a save of the task file, same as ticking a box in the Hub today. Do not push task edits into the active note's undo stack.
- **No keyboard shortcut by default.** The command palette entry is enough. Default shortcuts have collided before; do not take a new chord here.
- **The detached Hub window does not grow into the board.** Detach still shows the list. The Board button still opens the main-area tab.

---

## 4. Current state (verified in code)

### 4.1 The task list

`Task` in `src/ui/productivity_panel.rs` is `completed`, `text`, and `priority` (`0`, `1` = `!`, `2` = `!!`). There is no column and no id.

`Task::from_markdown` accepts only `- [ ]`, `- [x]`, and `- [X]`. Priority is a `!! ` or `! ` prefix on the text. The add box uses this when the typed line already looks like a checklist line. Otherwise it stores an unchecked task with priority 0. Text is capped at 500 characters.

The card UI is a vertical list: up/down arrows, checkbox, priority chip, wrapping label, delete. The list scrolls inside a 220 px area. The header badge is `completed/total`.

Checking the box sets `completed` and marks the list dirty. It does not move the row.

### 4.2 Save and load

`save_tasks` / `load_tasks` read and write `<workspace>/.ferrite/tasks.json` with a `.bak` rename. `show_content` writes on the next frame when `tasks_dirty` is set. `save_all` runs again on workspace switch and on app exit.

No workspace means an empty in-memory list and the banner `productivity.workspace_hint`. Switching workspace saves the old list and loads the new one.

`.ferrite` is hidden from the file tree because dot entries are skipped (`src/workspaces/file_tree.rs`).

### 4.3 Where a wide view can live

`SpecialTabKind` (`src/state.rs`) is Settings, About, and Welcome. Those tabs draw their own content, have no view mode, and do not prompt to save. A board tab belongs beside them.

`egui::DragAndDrop` is already used for editor tabs (`src/app/central_panel.rs`) and terminal tabs (`src/ui/terminal_panel.rs`). Use that. Do not add a drag-and-drop crate.

Commands live in `src/app/commands.rs`. New visible strings go in all ten `locales/*.yaml` files. `productivity.tasks.*` in `locales/en.yaml` is the English source for this panel.

---

## 5. File format

Path: `<workspace>/.ferrite/tasks.md`.

Ferrite writes this shape:

```markdown
## To do

- [ ] terminal layout bugs
- [ ] !! edit in codeblock flicker bug in rendered mode

## Doing

- [ ] flicker, rendered view, after code block

## Done

- [x] add tab support in csv rendered view
```

Rules:

- The column headings Ferrite writes are exactly `## To do`, `## Doing`, and `## Done`, in that order. They stay English in the file. The on-screen names come from locale strings, so changing the UI language does not rewrite the file.
- A task line is one line `Task::from_markdown` already accepts, written at the start of the line (no indent).
- Done tasks are written `- [x]`. To do and Doing tasks are written `- [ ]`.
- Priority is written back as the `!! ` or `! ` prefix, the same way `Task::to_markdown` does today.
- Blank lines between items are allowed on read and are not tasks.
- A line Ferrite does not recognize (a note, a different heading, an indented checklist line) is kept. On save it is written back after the three columns, in its original order, under the heading `## Notes` if it was not already inside a block Ferrite is keeping verbatim. See §5.1.
- The file is the whole board. Ferrite does not look at other markdown files.

### 5.1 Reading

Walk the file line by line.

- `## To do`, `## Doing`, or `## Done` (trim, case-insensitive, one space as written) selects the current column. `## Todo` and `## In progress` are accepted as aliases of To do and Doing on **read**. Ferrite rewrites them to the canonical headings on the next save.
- A task line while a column is selected becomes a card in that column. The checkbox is then overwritten by the column: a `[x]` under To do still loads as To do, and the next save writes `[ ]`.
- A task line before any column heading uses the checkbox: `[x]` goes to Done, `[ ]` goes to To do.
- Every other non-empty line is kept as leftover text, in order.
- Ids are not stored in the file. On load, assign `1..n` in file order. New tasks take the next number. The id exists only in memory so a drag can find the card after the list shifts.

### 5.2 Writing

Write the three columns in order, skipping empty task lists but still writing the heading, so an empty Doing column comes back as Doing.

```markdown
## To do

- [ ] …

## Doing

## Done

- [x] …
```

If there is leftover text, append it after Done:

```markdown
## Notes

the lines we did not understand, unchanged
```

Use the same atomic write as `save_tasks`: write a sibling temp file, then rename it over `tasks.md`. On failure, log a warning and leave the previous file in place.

If `tasks.md` exists and cannot be parsed as UTF-8, do not replace it. Log a warning, show an error line on the board, and keep the in-memory list unchanged.

### 5.3 Importing `tasks.json`

When the workspace is set:

1. If `tasks.md` exists, load it. Do not read `tasks.json`.
2. If `tasks.md` does not exist and `tasks.json` does, parse the JSON with the **old** shape (`completed`, `text`, `priority` only). Checked tasks become Done. Unchecked tasks become To do. Order and priority stay. Write `tasks.md`. If that write succeeds, rename `tasks.json` to `tasks.json.imported`. If the write fails, keep using the imported list in memory and leave `tasks.json` where it is.
3. If neither file exists, start with an empty list.

Do not delete `tasks.json.imported`. A future downgrade can still see it. Ferrite does not load it.

---

## 6. Functional requirements

### 6.1 One task list

**Behavior.**

- Extend `Task` with `column` (`Todo`, `Doing`, `Done`) and an in-memory `id`.
- `completed` is true only when `column` is Done. Set the column, then derive `completed`. Do not store a second opinion.
- `ProductivityPanel.tasks` is the only live copy. The Hub list and the board tab both read and write it.
- A change sets `tasks_dirty`. The existing end-of-frame save writes `tasks.md` instead of `tasks.json`.
- No workspace: keep the list in memory, write nothing, keep the banner.

**Key files.** `src/ui/productivity_panel.rs` for the list owner and the save trigger. Parsing, column moves, and markdown read/write go in a new `src/ui/task_board.rs` so the panel file does not also become the board painter.

**Acceptance.**

1. A task moved to Done is `[x]` in `tasks.md` under `## Done`.
2. A task moved to Doing is `[ ]` under `## Doing`.
3. Reloading the workspace shows the same columns, order, text, and priority.
4. A failed write leaves the previous `tasks.md` unchanged.
5. `tasks.json` is imported once, then renamed, and is not read on the next launch.
6. A note line in the file survives a card move and comes back under `## Notes`.

### 6.2 The Hub list

The list stays in the task card. It becomes three groups inside the same 220 px scroll: To do, then Doing, then Done.

- A group with no tasks is omitted here. The board still shows the empty column.
- The header badge stays `completed/total`, which is Done-count / all tasks.
- Up and down move a task inside its own group. They do not carry it into the next column.
- The checkbox moves the task: checked → end of Done; unchecked → end of To do.
- Delete removes the task.
- The add box is unchanged. Plain text and `- [ ]` lines go to the end of To do. A `- [x]` line goes to the end of Done. `!` and `!!` still set priority. The 500-character cap stays.
- The card header gains a **Board** button.

**Acceptance.**

1. Ticking a To do row makes it the last Done row, and the board shows the same move.
2. Unticking a Done row appends it to To do.
3. Up/down does not jump across groups.
4. An empty Doing group adds no header in the sidebar.

### 6.3 The board tab

**Behavior.**

- `SpecialTabKind::TaskBoard`. Title and icon from locale strings. Opening it focuses an existing board tab instead of opening a second one.
- Opened from the Hub **Board** button and from a command-palette command **Task board**. No default key binding.
- The tab body is three equal columns. Each column scrolls on its own. A narrow window scrolls the three columns sideways rather than squeezing a column below about 180 px.
- Column header: translated name, then the count.
- An empty column shows a one-line hint (`productivity.tasks.board_empty`).
- A card shows, in order: a drag grip, the checkbox, the priority chip when priority is 1 or 2, the title, a delete button.
- The grip is the drag source. The checkbox, the title, and delete are not drag sources.
- Clicking the title turns it into a single-line editor. Enter saves the text. Escape cancels. An empty title is rejected and the old text stays. The 500-character cap applies.
- Checkbox and delete follow the same rules as the Hub list.
- The add box sits above the columns and uses the same add rules as the Hub.
- Closing the tab does not clear the tasks. The list in the Hub remains.

**Drag.**

- Payload is the task `id` (`egui::DragAndDrop`), the same mechanism as tab drags.
- Dropping on a card inserts this task before that card, in that card's column.
- Dropping on the column background, or on the empty hint, appends to that column.
- A drop that does not change column or order does not mark the list dirty.
- The move happens on drop. The list does not reorder on every frame of the drag.

**Acceptance.**

1. Dragging the last To do card onto Doing leaves it unchecked, in Doing, and the Hub group follows.
2. Dragging a card onto the top card of Done inserts it first in Done and writes `[x]`.
3. Clicking the checkbox on a Doing card moves it to the end of Done.
4. Editing a title and pressing Enter changes the line text and keeps the column and the priority prefix.
5. Escape during title edit restores the previous text and does not save.
6. Opening Board twice focuses one tab.

### 6.4 Locales

Add keys under `productivity.tasks` in all ten `locales/*.yaml` files (`en`, `de`, `es`, `ja`, `zh_Hans`, `ru`, `pt`, `cs`, `nb_NO`, `et`):

| Key | English |
|-----|---------|
| `board` | Board |
| `board_title` | Task board |
| `column.todo` | To do |
| `column.doing` | Doing |
| `column.done` | Done |
| `board_empty` | Nothing here |
| `edit_hint` | Click to edit |
| `drag` | Drag to move |

The command-palette label uses `board_title`. Ship English for every file in this change; translators can replace the other nine. Do not leave a key missing, or the UI will show the key.

---

## 7. Tests

Automated, next to the parser (no egui window):

- Round-trip: three columns, mixed priorities, blank lines, come back as the same tasks.
- `[x]` under `## To do` loads as To do and is written back as `- [ ]`.
- A task line before any heading follows the checkbox.
- `## Todo` and `## In progress` map to To do and Doing and are rewritten to the canonical headings.
- Leftover lines survive a move and are appended under `## Notes`.
- Move to Done, move to Doing, reorder inside one column, checkbox to Done, uncheck to the end of To do.
- JSON import: checked, unchecked, `!`, `!!`, original order. Missing `tasks.md` triggers it. Present `tasks.md` skips it.
- Add-box parsing: plain text → To do; `- [x] !! Ship` → Done with priority 2.
- Empty title edit is rejected.

Manual, once the tab exists:

- Workspace with the tasks from a normal Hub session: list groups match the board, drag between all three columns, reload the app, confirm `tasks.md`.
- Tick and untick from the list while the board tab is open.
- Edit a title, Escape, edit again, Enter.
- Open a folder that only has the old `tasks.json`. Confirm the board, then confirm the json file was renamed and a second launch does not duplicate the tasks.
- No workspace: banner shows, board opens, restart loses those tasks (same as the list today).
- Light and dark theme. A long title wraps inside the card and does not widen the window.

No screenshot harness. `cargo test` filters cover the parse, move, and import functions.

---

## 8. Suggested task split

When this is parsed into a queue, use this order. Each item is one parent task.

1. **Task file** — column model, markdown read/write, leftover lines, JSON import, tests (§5, §6.1).
2. **Hub list** — groups, checkbox moves the column, up/down stays inside the group, save `tasks.md` (§6.2).
3. **Board tab** — three columns, cards, drag and drop, title edit, add and delete (§6.3).
4. **Entry points and strings** — Board button, command palette, ten locale files (§6.4).
5. **Docs** — `docs/technical/productivity/task-board.md` and one bullet in `docs/index.md`.

---

## 9. Docs

When this ships, add `docs/technical/productivity/task-board.md` (file shape, column/checkbox rule, JSON import, where the tab is opened from) and a single bullet in `docs/index.md`. Point `docs/technical/productivity/productivity-panel.md` at it from the Tasks section so the JSON path is described as the legacy import.
