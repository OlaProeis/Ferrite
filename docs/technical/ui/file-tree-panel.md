# Workspace File Tree Panel

## Overview

Left sidebar in workspace mode showing the lazy-loaded project file tree. Supports expand/collapse, click-to-open, Git status badges, and context-menu file operations. Row styling highlights hover and the file matching the active document tab ([#135](https://github.com/OlaProeis/Ferrite/issues/135)).

## Key Files

- `src/ui/file_tree.rs` — Panel UI (`FileTreePanel`, row rendering, context menu)
- `src/workspaces/file_tree.rs` — Tree data (`FileTreeNode`, lazy directory scan)
- `src/app/mod.rs` — Wires panel into layout; passes active tab path and accent each frame

## Row Styling

Each tree row is a single `allocate_exact_size` hit target. Background is painted before icon and label text.

| State | Background | Icon | Label |
|-------|------------|------|-------|
| Default | none | theme text color | Git-status tint or default text |
| Hover | neutral tint (`hover_bg`) | slightly brighter text | unchanged |
| Active tab | `accent::panel_highlight_fill` | user accent | `Inter-Bold`, high-contrast text |

Active styling applies to **files only** (`is_active_file_row`). Directories never receive active emphasis even if paths coincidentally match.

Active takes precedence over hover when both apply.

## Active Tab Path

`FileTreePanel::show()` accepts `active_tab_path: Option<&Path>` and `ui_accent: Color32`.

The app resolves these each frame from `AppState::active_tab()`:

```rust
let active_tab_path = self.state.active_tab().and_then(|tab| tab.path.as_deref());
let output = self.file_tree_panel.show(
    ui,
    &workspace.file_tree,
    workspace_name,
    is_dark,
    git_statuses.as_ref(),
    active_tab_path,
    self.state.settings.ferrite_accent_rgb(),
);
```

The panel compares the active path and workspace root in the focused window with the previous selection. When either changes, a rendered file row calls `scroll_to_me(None)`, moving only as far as needed to show it. Background windows still highlight their own tabs using direct `Path` equality.

If the row is hidden, `FileTreeOutput::reveal_file` loads just the directories along that path using the workspace's hidden patterns. Only a matching file expands its ancestors. The panel then scrolls on the next frame. Collapsing an ancestor cancels the reveal, including a pending one. Later frames leave manual scrolling and collapsed folders alone.

Save As queues a refresh for a new workspace path, even when the file watcher reports only a modification. If the first lookup missed the file, a refresh checks for it without opening folders. The focused window retries the reveal once the file appears. A failed directory scan stays retryable, while a successful scan of an empty folder is cached.

Tabs whose path is outside the workspace (or untitled tabs with `path: None`) simply match no row; no panic.

## Testing

Unit test `is_active_file_row` in `src/ui/file_tree.rs` covers file vs directory, `None` path, and mismatched paths.

Open two files in distant folders, collapse one folder and switch to its tab. Confirm the folder opens and the highlighted file becomes visible. Collapse it again and scroll elsewhere. It should stay collapsed until you switch away and back. Check that keyboard focus stays in the editor.
