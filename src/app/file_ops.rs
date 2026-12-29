//! File operations for the Ferrite application.
//!
//! This module contains handlers for file open, save, save-as, workspace
//! management, drag-and-drop, file tree context actions, file watcher events,
//! and git auto-refresh.

use super::types::FileLoadMsg;
use super::{viewport_for_tab, FerriteApp};
use crate::config::ViewMode;
use crate::files::dialogs::{
    open_folder_dialog, open_multiple_files_dialog, portal_install_instructions, save_file_dialog,
    DialogResult,
};
use crate::path_utils::{assets_dir_for_write, open_in_file_manager};
use crate::state::{
    complete_external_file_open, is_external_open_extension, FileType, OpenResult, SaveCompletion,
};
use crate::string_utils::{char_index_to_byte_index, rope_line_col_to_char_index};
use crate::ui::{FileOperationDialog, FileTreeContextAction, SearchNavigationTarget};
use eframe::egui;
use log::{debug, info, trace, warn};
use rust_i18n::t;
use std::path::{Path, PathBuf};

/// File size threshold (bytes) above which background thread loading is used.
/// Files below this threshold are loaded synchronously (fast enough for UI).
const BACKGROUND_LOAD_THRESHOLD: u64 = 5 * 1024 * 1024; // 5 MB

/// Chunk size for background file reading (controls progress update granularity).
const LOAD_CHUNK_SIZE: usize = 1024 * 1024; // 1 MB

/// Reload unmodified open tabs from disk for external file watcher events.
///
/// Paths that match a recent own save should be filtered before calling this
/// (see [`crate::state::AppState::consume_own_write_event`]).
pub(crate) fn handle_external_file_modifications(
    state: &mut crate::state::AppState,
    modified_files: &[PathBuf],
) -> usize {
    let mut reloaded_count = 0;
    let tab_count = state.tab_count();

    for path in modified_files {
        match std::fs::read(path) {
            Ok(bytes) => {
                for idx in 0..tab_count {
                    let should_reload = state
                        .tab(idx)
                        .map(|tab| tab.path.as_ref() == Some(path) && !tab.is_modified())
                        .unwrap_or(false);
                    let has_unsaved = state
                        .tab(idx)
                        .map(|tab| tab.path.as_ref() == Some(path) && tab.is_modified())
                        .unwrap_or(false);

                    if should_reload {
                        if let Some(tab) = state.tab_mut(idx) {
                            tab.apply_external_disk_reload(bytes.clone());
                            let max_chars = tab.document().len();
                            let current_cursor = tab.cursors.primary().head.min(max_chars);
                            tab.pending_cursor_restore = Some(current_cursor);
                            reloaded_count += 1;
                            debug!("Reloaded externally modified file: {}", path.display());
                        }
                        break;
                    } else if has_unsaved {
                        warn!(
                            "File modified externally but tab has unsaved changes: {}",
                            path.display()
                        );
                        break;
                    }
                }
            }
            Err(e) => {
                warn!(
                    "Failed to read externally modified file {}: {}",
                    path.display(),
                    e
                );
            }
        }
    }

    reloaded_count
}

impl FerriteApp {
    /// Resolve `OpenedExternal` by launching the OS default app; pass through other results.
    pub(crate) fn finalize_open_result(
        &mut self,
        path: &Path,
        result: OpenResult,
        app_time: Option<f64>,
    ) -> OpenResult {
        if matches!(result, OpenResult::OpenedExternal) {
            let time = app_time.unwrap_or_else(|| self.get_app_time());
            if complete_external_file_open(&mut self.state, path, time) {
                OpenResult::OpenedExternal
            } else {
                OpenResult::Failed(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    "Could not open in default application",
                ))
            }
        } else {
            result
        }
    }

    /// Document window for menus, shortcuts, and single-instance IPC (last-focused).
    pub(crate) fn focused_file_open_window(&self) -> crate::state::WindowId {
        self.state.file_open_target_window(None)
    }

    /// Document window for in-viewport actions (file tree, drag-drop, editor links).
    pub(crate) fn viewport_file_open_window(&self) -> crate::state::WindowId {
        self.state
            .file_open_target_window(Some(self.state.working_window_id))
    }

    /// Handle the "File > Open" action.
    ///
    /// Opens a native file dialog allowing multiple file selection and loads
    /// each selected file into a new tab.
    pub(crate) fn handle_open_file(&mut self) {
        // Get the last open directory from recent files, if available
        let initial_dir = self
            .state
            .settings
            .recent_files
            .first()
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf());

        // Open the native file dialog (supports multiple selection)
        let result = open_multiple_files_dialog(initial_dir.as_ref());

        // Handle dialog result, checking for portal failures
        let paths = match result {
            DialogResult::Success(p) => p,
            DialogResult::Cancelled => {
                debug!("File dialog cancelled");
                return;
            }
            DialogResult::Failed {
                is_portal_error,
                desktop_env,
            } => {
                if is_portal_error {
                    self.show_portal_error_dialog(desktop_env, "open");
                }
                return;
            }
        };

        let file_count = paths.len();
        let mut success_count = 0;
        let mut last_error: Option<String> = None;

        let target_window = self.focused_file_open_window();
        for path in paths {
            info!("Opening file: {}", path.display());
            let time = self.get_app_time();
            match self.open_file_smart_in_window(
                path.clone(),
                true,
                Some(time),
                Some(target_window),
            ) {
                OpenResult::OpenedTab(tab_index) => {
                    success_count += 1;
                    self.pending_cjk_check = true;
                    // Check for auto-save recovery (skip for loading tabs)
                    if !self
                        .state
                        .tab_in_window(target_window, tab_index)
                        .map(|t| t.is_loading())
                        .unwrap_or(false)
                    {
                        self.check_auto_save_recovery_in_window(target_window, tab_index);
                    }
                }
                OpenResult::OpenedExternal => {
                    success_count += 1;
                }
                OpenResult::Failed(e) => {
                    warn!("Failed to open file {}: {}", path.display(), e);
                    last_error =
                        Some(t!("error.open_file_failed", error = e.to_string()).to_string());
                }
            }
        }

        // Show toast for multiple files opened
        if file_count > 1 && success_count > 0 {
            let time = self.get_app_time();
            self.state.show_toast(
                t!("notification.opened_files", count = success_count).to_string(),
                time,
                2.0,
            );
        }

        // Show error toast if any file failed to open (external failures already toasted)
        if let Some(error) = last_error {
            let time = self.get_app_time();
            self.state.show_toast(error, time, 4.0);
        }
    }

    /// Open a file, using background loading for large files.
    ///
    /// Files above `BACKGROUND_LOAD_THRESHOLD` are loaded in a background thread
    /// with progress updates. Smaller files use synchronous loading as before.
    /// Open a file, using background loading for large files (>5 MB).
    ///
    /// Files above `BACKGROUND_LOAD_THRESHOLD` are loaded in a background thread
    /// with progress updates. Smaller files use synchronous loading as before.
    pub(crate) fn open_file_smart(
        &mut self,
        path: PathBuf,
        focus: bool,
        app_time: Option<f64>,
    ) -> OpenResult {
        self.open_file_smart_in_window(path, focus, app_time, None)
    }

    /// Open a file in a specific document window (or the focused window when `None`).
    pub(crate) fn open_file_smart_in_window(
        &mut self,
        path: PathBuf,
        focus: bool,
        app_time: Option<f64>,
        target_window: Option<crate::state::WindowId>,
    ) -> OpenResult {
        if is_external_open_extension(&path) {
            return self.finalize_open_result(&path, OpenResult::OpenedExternal, app_time);
        }

        // Delegate to synchronous path for already-open, image, and PDF files
        if self.state.find_tab_by_path(&path).is_some()
            || FileType::from_path(&path).is_image()
            || FileType::from_path(&path).is_pdf()
        {
            let result =
                self.state
                    .open_file_with_focus(path.clone(), focus, app_time, target_window);
            return self.finalize_open_result(&path, result, app_time);
        }

        let metadata = match std::fs::metadata(&path) {
            Ok(m) => m,
            Err(e) => return OpenResult::Failed(e),
        };
        let file_size = metadata.len();

        if file_size >= BACKGROUND_LOAD_THRESHOLD {
            let (tab_index, tab_id) =
                self.state
                    .open_file_loading(path.clone(), file_size, focus, target_window);
            self.spawn_file_loader(tab_id, path);

            if let Some(time) = app_time {
                let size_mb = file_size / (1024 * 1024);
                self.state.show_toast(
                    t!(
                        "notification.large_file_loading",
                        size = size_mb.to_string()
                    )
                    .to_string(),
                    time,
                    3.0,
                );
            }
            OpenResult::OpenedTab(tab_index)
        } else {
            let result =
                self.state
                    .open_file_with_focus(path.clone(), focus, app_time, target_window);
            self.finalize_open_result(&path, result, app_time)
        }
    }

    /// Spawn a background thread that reads a file in chunks, sending progress updates.
    fn spawn_file_loader(&mut self, tab_id: usize, path: PathBuf) {
        let tx = self.file_load_tx.clone();

        let handle = std::thread::spawn(move || {
            use std::io::Read;

            let file = match std::fs::File::open(&path) {
                Ok(f) => f,
                Err(e) => {
                    let _ = tx.send(FileLoadMsg::Error {
                        tab_id,
                        error: format!("Failed to open: {}", e),
                    });
                    return;
                }
            };

            let total_size = file.metadata().map(|m| m.len()).unwrap_or(0);
            let mut reader = std::io::BufReader::with_capacity(LOAD_CHUNK_SIZE, file);
            let mut bytes = Vec::with_capacity(total_size as usize);
            let mut buf = vec![0u8; LOAD_CHUNK_SIZE];

            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        bytes.extend_from_slice(&buf[..n]);
                        let _ = tx.send(FileLoadMsg::Progress {
                            tab_id,
                            bytes_loaded: bytes.len() as u64,
                        });
                    }
                    Err(e) => {
                        let _ = tx.send(FileLoadMsg::Error {
                            tab_id,
                            error: format!("Read error: {}", e),
                        });
                        return;
                    }
                }
            }

            // Check for binary content before sending
            if crate::state::should_open_externally(&path, &bytes) {
                let _ = tx.send(FileLoadMsg::OpenExternal { tab_id, path });
                return;
            }

            let _ = tx.send(FileLoadMsg::Complete { tab_id, bytes });
        });

        self.loading_tasks.insert(tab_id, handle);
    }

    /// Poll the file load channel and apply progress/completion/error messages.
    ///
    /// Called each frame from `update()`. Non-blocking: drains all pending messages.
    pub(crate) fn poll_file_load_messages(&mut self, ctx: &egui::Context) {
        while let Ok(msg) = self.file_load_rx.try_recv() {
            match msg {
                FileLoadMsg::Progress {
                    tab_id,
                    bytes_loaded,
                } => {
                    if let Some(tab) = self.state.tab_by_id_mut(tab_id) {
                        if let crate::state::TabContent::Loading(ref mut progress) = tab.tab_content
                        {
                            progress.bytes_loaded = bytes_loaded;
                        }
                    }
                    ctx.request_repaint();
                }
                FileLoadMsg::Complete { tab_id, bytes } => {
                    let auto_save = self.state.settings.auto_save_enabled_default;
                    let file_path = self.state.tab_by_id(tab_id).and_then(|t| t.path.clone());
                    let (view_mode, split_ratio) = file_path
                        .as_ref()
                        .map(|p| self.state.opening_view_prefs_for_path(p))
                        .unwrap_or((self.state.settings.default_view_mode, 0.5));

                    if let Some(tab) = self.state.tab_by_id_mut(tab_id) {
                        let file_size = bytes.len() as f64 / (1024.0 * 1024.0);
                        tab.finish_loading(bytes, auto_save, view_mode);
                        tab.split_ratio = split_ratio;

                        if tab.view_mode == crate::config::ViewMode::Split
                            && !tab.file_type().supports_split()
                        {
                            tab.view_mode = crate::config::ViewMode::Raw;
                        }

                        let time = self.get_app_time();
                        self.state.show_toast(
                            t!(
                                "notification.file_loaded",
                                size = format!("{:.1}", file_size)
                            )
                            .to_string(),
                            time,
                            2.0,
                        );
                    }

                    self.loading_tasks.remove(&tab_id);
                    self.pending_cjk_check = true;
                    ctx.request_repaint();
                }
                FileLoadMsg::Error { tab_id, error } => {
                    if let Some(tab) = self.state.tab_by_id_mut(tab_id) {
                        tab.fail_loading(error.clone());
                    }
                    self.loading_tasks.remove(&tab_id);

                    let time = self.get_app_time();
                    self.state.show_toast(
                        t!("notification.file_load_failed", error = error).to_string(),
                        time,
                        4.0,
                    );
                    ctx.request_repaint();
                }
                FileLoadMsg::OpenExternal { tab_id, path } => {
                    self.state.close_loading_tab_by_id(tab_id);
                    self.loading_tasks.remove(&tab_id);
                    let time = self.get_app_time();
                    complete_external_file_open(&mut self.state, &path, time);
                    ctx.request_repaint();
                }
            }
        }
    }

    /// Handle the "File > Save" action.
    ///
    /// Saves the current document to its existing file path.
    /// If the document has no path, triggers "Save As" instead.
    pub(crate) fn handle_save_file(&mut self, ctx: &egui::Context) {
        // Special tabs (settings, about) cannot be saved
        if self
            .state
            .active_tab()
            .map(|t| t.is_special())
            .unwrap_or(false)
        {
            return;
        }

        self.commit_pending_rendered_edits(ctx);

        // Check if the active tab has a path
        let has_path = self
            .state
            .active_tab()
            .map(|t| t.path.is_some())
            .unwrap_or(false);

        if has_path {
            // Save to existing path
            let path_display = self
                .state
                .active_tab()
                .and_then(|t| t.path.as_ref())
                .map(|p| p.display().to_string())
                .unwrap_or_default();

            // Get tab ID before save for cleanup
            let tab_id = self.state.active_tab().map(|t| t.id);

            match self.state.save_active_tab() {
                Ok(SaveCompletion::Written) => {
                    debug!("File saved successfully");
                    let time = self.get_app_time();
                    self.state.show_toast(
                        t!("notification.saved", path = path_display).to_string(),
                        time,
                        3.0,
                    );

                    // Clean up auto-save temp file after successful manual save
                    if let Some(id) = tab_id {
                        self.cleanup_auto_save_for_tab(id);
                    }

                    // Trigger git status refresh after successful save
                    self.request_git_refresh();

                    // Update backlink index incrementally for the saved file
                    if let Some(path) = self.state.active_tab().and_then(|t| t.path.clone()) {
                        if self.state.backlink_index.is_built {
                            self.state.backlink_index.update_file(&path);
                        }
                        self.backlinks_need_refresh = true;
                    }
                }
                Ok(SaveCompletion::RefusedLossyEncoding) => {
                    debug!("Save refused: encoding cannot represent every character");
                    ctx.request_repaint();
                }
                Err(e) => {
                    warn!("Failed to save file: {}", e);
                    self.state
                        .show_error(t!("error.save_failed", error = e.to_string()).to_string());
                }
            }
        } else {
            // No path set, trigger Save As
            self.handle_save_as_file(ctx);
        }
    }

    /// Reload the active tab from disk, prompting before discarding unsaved edits.
    pub(crate) fn handle_reload_from_disk(&mut self, ctx: &egui::Context) {
        if self.terminal_panel_state.terminal_has_focus {
            return;
        }

        if self
            .state
            .active_tab()
            .map(|t| t.is_special() || t.is_image_viewer() || t.is_pdf_viewer() || t.is_loading())
            .unwrap_or(false)
        {
            return;
        }

        // Flush pending rendered-mode edits into `tab.content` BEFORE the
        // modified check inside request_reload_from_disk — otherwise un-flushed
        // session edits make the tab look clean and get silently discarded.
        if let Some(tab_id) = self.state.active_tab().map(|t| t.id) {
            self.flush_tab_rendered_session(ctx, tab_id);
        }

        let index = self.state.active_tab_index();
        if self.state.request_reload_from_disk(index) {
            let time = self.get_app_time();
            let name = self
                .state
                .active_tab()
                .and_then(|t| t.path.as_ref())
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or("file");
            self.state.show_toast(
                t!("notification.reloaded_single", name = name).to_string(),
                time,
                3.0,
            );
        }
    }

    /// Handle the "File > Save As" action.
    ///
    /// Opens a native save dialog and saves the document to the selected location.
    pub(crate) fn handle_save_as_file(&mut self, ctx: &egui::Context) {
        // Get initial directory from current file or recent files
        let initial_dir = self
            .state
            .active_tab()
            .and_then(|t| t.path.as_ref())
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf())
            .or_else(|| {
                self.state
                    .settings
                    .recent_files
                    .first()
                    .and_then(|p| p.parent())
                    .map(|p| p.to_path_buf())
            });

        // Get default filename from current tab
        let default_name = self
            .state
            .active_tab()
            .and_then(|t| t.path.as_ref())
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| "untitled.md".to_string());

        // Open the native save dialog
        let save_result = save_file_dialog(initial_dir.as_ref(), Some(&default_name));

        let path = match save_result {
            DialogResult::Success(p) => p,
            DialogResult::Cancelled => {
                debug!("Save dialog cancelled");
                return;
            }
            DialogResult::Failed {
                is_portal_error,
                desktop_env,
            } => {
                if is_portal_error {
                    self.show_portal_error_dialog(desktop_env, "save");
                }
                return;
            }
        };
        info!("Saving file as: {}", path.display());

        self.commit_pending_rendered_edits(ctx);

        // Get old path and tab ID before save for cleanup
        let old_path = self.state.active_tab().and_then(|t| t.path.clone());
        let tab_id = self.state.active_tab().map(|t| t.id);

        match self.state.save_active_tab_as(path.clone()) {
            Ok(SaveCompletion::Written) => {
                let time = self.get_app_time();
                self.state.show_toast(
                    t!("notification.saved", path = path.display().to_string()).to_string(),
                    time,
                    3.0,
                );

                // Clean up auto-save temp files after successful manual save
                // (both old path and new path, in case they differ)
                if let Some(id) = tab_id {
                    use crate::config::delete_auto_save;
                    // Clean up old path's auto-save
                    delete_auto_save(id, old_path.as_ref());
                    // Clean up new path's auto-save (in case it exists)
                    delete_auto_save(id, Some(&path));
                    debug!("Cleaned up auto-save temp files for tab {}", id);
                }

                // Trigger git status refresh after successful save
                self.request_git_refresh();

                // Update backlink index incrementally and refresh backlinks
                if self.state.backlink_index.is_built {
                    self.state.backlink_index.update_file(&path);
                }
                self.backlinks_need_refresh = true;
            }
            Ok(SaveCompletion::RefusedLossyEncoding) => {
                debug!("Save As refused: encoding cannot represent every character");
                ctx.request_repaint();
            }
            Err(e) => {
                warn!("Failed to save file: {}", e);
                self.state
                    .show_error(t!("error.save_failed", error = e.to_string()).to_string());
            }
        }
    }

    /// Save every modified tab that would prompt on exit, optionally scoped
    /// to a single document window.
    ///
    /// Used by the exit / window-close confirmation dialog's **Save** button
    /// so that all unsaved tabs are saved — not just the active one (saving
    /// only the active tab left the dialog stuck open when 2+ tabs were
    /// modified).
    ///
    /// Path-backed tabs are saved directly. Pathless tabs are activated one
    /// at a time and routed through the blocking "Save As" dialog; if the
    /// user cancels one, that tab stays modified and `false` is returned so
    /// the caller keeps its confirmation dialog open.
    ///
    /// Returns `true` when every tab that needed saving was saved.
    pub(crate) fn handle_save_all_modified_tabs(
        &mut self,
        ctx: &egui::Context,
        window_scope: Option<crate::state::WindowId>,
    ) -> bool {
        use crate::state::SavePromptContext;

        self.commit_pending_rendered_edits(ctx);

        // Snapshot ids first; saving mutates tab state.
        let scoped_ids: Vec<usize> = match window_scope {
            Some(window_id) => self
                .state
                .window_by_id(window_id)
                .map(|w| w.tab_ids.clone())
                .unwrap_or_default(),
            None => self.state.tabs().iter().map(|t| t.id).collect(),
        };

        // A window close purges that window's tabs, so modified untitled notes
        // must be saved too. At app exit the Quick note workflow leaves them to
        // session recovery (QA ISS-38).
        let prompt_context = if window_scope.is_some() {
            SavePromptContext::TabClose
        } else {
            SavePromptContext::AppExit
        };

        let mut all_saved = true;
        let mut saved_any = false;

        for tab_id in scoped_ids {
            let (needs_save, path) = match self.state.tab_by_id(tab_id) {
                Some(tab) => (
                    tab.should_prompt_to_save(&self.state.settings, prompt_context),
                    tab.path.clone(),
                ),
                None => continue,
            };
            if !needs_save {
                continue;
            }

            if path.is_some() {
                match self.state.save_tab_by_id(tab_id) {
                    Ok(SaveCompletion::Written) => {
                        saved_any = true;
                        // Manual save supersedes the autosave temp backup.
                        crate::config::delete_auto_save(tab_id, path.as_ref());
                    }
                    Ok(SaveCompletion::RefusedLossyEncoding) => {
                        // Dialog is open. Stop so a later tab cannot replace it.
                        all_saved = false;
                        break;
                    }
                    Err(e) => {
                        warn!("Failed to save tab {} during save-all: {}", tab_id, e);
                        self.state
                            .show_error(t!("error.save_failed", error = e.to_string()).to_string());
                        all_saved = false;
                    }
                }
            } else {
                // Pathless tab: needs the (blocking) Save As dialog, which
                // operates on the active tab — activate it first.
                if self.activate_tab_by_id(ctx, tab_id) {
                    self.handle_save_as_file(ctx);
                }
                let still_modified = self
                    .state
                    .tab_by_id(tab_id)
                    .map(|t| t.is_modified())
                    .unwrap_or(false);
                if still_modified {
                    // Save As was cancelled, failed, or is waiting on the
                    // lossy-encoding dialog. Stop if that dialog is open so a
                    // later tab cannot replace it.
                    all_saved = false;
                    if self.state.ui.show_encoding_lossy_save_dialog {
                        break;
                    }
                } else {
                    saved_any = true;
                }
            }
        }

        if saved_any {
            self.request_git_refresh();
        }
        all_saved
    }

    /// Make the given tab active in whichever window contains it.
    ///
    /// Returns `false` if the tab is not in any window strip.
    fn activate_tab_by_id(&mut self, ctx: &egui::Context, tab_id: usize) -> bool {
        self.flush_active_rendered_session(ctx);
        let Some((window_id, strip_idx)) = self.state.windows.iter().find_map(|w| {
            w.tab_ids
                .iter()
                .position(|&id| id == tab_id)
                .map(|i| (w.id, i))
        }) else {
            return false;
        };
        self.state.working_window_id = window_id;
        self.state.focused_window_id = window_id;
        if let Some(window) = self.state.window_by_id_mut(window_id) {
            window.active_tab_index = strip_idx;
        }
        if let Some(tab) = self.state.tab_by_id_mut(tab_id) {
            tab.needs_focus = true;
        }
        true
    }

    /// Handle the "File > Open Workspace" action.
    ///
    /// Opens a native folder dialog and switches to workspace mode.
    /// On Linux/Flatpak, rfd uses xdg-desktop-portal automatically, which
    /// grants the sandbox access to the user-selected directory.
    pub(crate) fn handle_open_workspace(&mut self, ctx: &egui::Context) {
        use crate::files::dialogs::is_flatpak;

        // Get initial directory from recent workspaces or recent files.
        // resolve_initial_dir (inside open_folder_dialog) will fall back to
        // $HOME if this is None, which is critical for Flatpak's portal dialog.
        let initial_dir = self
            .state
            .settings
            .recent_workspaces
            .first()
            .cloned()
            .or_else(|| {
                self.state
                    .settings
                    .recent_files
                    .first()
                    .and_then(|p| p.parent())
                    .map(|p| p.to_path_buf())
            });

        if is_flatpak() {
            debug!("Running in Flatpak sandbox, folder dialog will use xdg-desktop-portal");
        }

        // Open the native folder dialog
        let folder_result = open_folder_dialog(initial_dir.as_ref());

        let folder_path = match folder_result {
            DialogResult::Success(p) => p,
            DialogResult::Cancelled => {
                debug!("Open workspace dialog cancelled");
                return;
            }
            DialogResult::Failed {
                is_portal_error,
                desktop_env,
            } => {
                if is_portal_error {
                    self.show_portal_error_dialog(desktop_env, "open folder");
                }
                return;
            }
        };

        info!("Opening workspace: {}", folder_path.display());

        // Verify the folder is accessible (important for Flatpak portal paths)
        if !folder_path.is_dir() {
            warn!(
                "Selected path is not accessible as a directory: {}",
                folder_path.display()
            );
            if is_flatpak() {
                self.state.show_error(
                    "Could not access the selected folder. The Flatpak sandbox may not have \
                     permission to read this location. Try selecting a folder inside your home directory."
                        .to_string(),
                );
            } else {
                self.state.show_error(
                    t!(
                        "error.open_workspace_failed",
                        error = "Path is not a directory"
                    )
                    .to_string(),
                );
            }
            return;
        }

        match self.state.open_workspace(folder_path.clone()) {
            Ok(_) => {
                let time = self.get_app_time();
                let folder_name = folder_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("folder");
                self.state.show_toast(
                    t!("notification.opened_workspace", name = folder_name).to_string(),
                    time,
                    2.5,
                );

                // Auto-load terminal layout if enabled
                if self.state.settings.terminal_auto_load_layout {
                    let layout_path = folder_path.join("terminal_layout.json");
                    if layout_path.exists() {
                        if let Ok(json) = std::fs::read_to_string(layout_path) {
                            if let Ok(workspace) =
                                serde_json::from_str::<crate::terminal::SavedWorkspace>(&json)
                            {
                                match self.terminal_panel_state.manager.load_workspace(workspace) {
                                    Ok(fws) => {
                                        self.terminal_panel_state.floating_windows.clear();
                                        for (layout, title, pos, size) in fws {
                                            let leaf = layout.first_leaf();
                                            let id = egui::ViewportId::from_hash_of(
                                                egui::Id::new("floating_term").with(leaf),
                                            );
                                            self.terminal_panel_state.floating_windows.push(
                                                crate::ui::FloatingWindow {
                                                    id,
                                                    layout,
                                                    title,
                                                    pos: pos.map(|(x, y)| egui::pos2(x, y)),
                                                    size: egui::vec2(size.0, size.1),
                                                    first_frame: true,
                                                },
                                            );
                                        }
                                        info!("Auto-loaded terminal layout from workspace root");
                                    }
                                    Err(e) => warn!("Failed to auto-load terminal layout: {}", e),
                                }
                            }
                        }
                    }
                }

                // Immediately save session to persist the workspace path
                self.force_session_save(Some(ctx));
            }
            Err(e) => {
                warn!("Failed to open workspace: {}", e);
                if is_flatpak() {
                    self.state.show_error(format!(
                        "Failed to open folder: {}. If running as Flatpak, ensure the folder \
                         was selected through the file dialog (portal access is required).",
                        e
                    ));
                } else {
                    self.state.show_error(
                        t!("error.open_workspace_failed", error = e.to_string()).to_string(),
                    );
                }
            }
        }
    }

    /// Handle closing the current workspace.
    ///
    /// Returns to single-file mode and hides workspace UI.
    pub(crate) fn handle_close_workspace(&mut self, ctx: &egui::Context) {
        if self.state.is_workspace_mode() {
            self.state.close_workspace();
            self.state.backlink_index.clear();
            self.backlinks_panel.clear();
            self.backlinks_need_refresh = true;
            let time = self.get_app_time();
            self.state
                .show_toast(t!("notification.workspace_closed").to_string(), time, 2.0);

            // Immediately save session to persist the mode change
            self.force_session_save(Some(ctx));
        }
    }

    /// Poll LSP manager events, detect settings toggle transitions, and surface
    /// spawn failures as dismissible toast notifications.
    pub(crate) fn handle_lsp_events(&mut self, _ctx: &egui::Context) {
        // Reset all LSP tracking when the workspace folder changes.
        let current_ws = self.state.workspace_root().map(|p| p.to_path_buf());
        if current_ws != self.lsp_status_workspace {
            self.lsp_status_workspace = current_ws;
            self.lsp_status_by_server.clear();
            self.lsp_opened_docs.clear();
            self.lsp_doc_versions.clear();
            self.lsp_last_edit_times.clear();
            self.lsp_last_change_sent.clear();
            self.lsp_tab_server.clear();
            self.lsp_open_doc_count.clear();
            self.lsp_idle_since.clear();
        }

        // When override paths change, stop all servers so on-demand restart
        // picks up the new program paths.
        let fp = crate::lsp::overrides_fingerprint(&self.state.settings.lsp_server_overrides);
        if fp != self.lsp_overrides_fingerprint {
            self.lsp_overrides_fingerprint = fp;
            if self.state.settings.lsp_enabled {
                self.state.lsp.stop_all_servers();
                self.lsp_status_by_server.clear();
                self.lsp_opened_docs.clear();
                self.lsp_doc_versions.clear();
                self.lsp_last_edit_times.clear();
                self.lsp_last_change_sent.clear();
                self.lsp_tab_server.clear();
                self.lsp_open_doc_count.clear();
                self.lsp_idle_since.clear();
            }
        }

        let lsp_now = self.state.settings.lsp_enabled;
        if lsp_now != self.lsp_was_enabled {
            self.lsp_was_enabled = lsp_now;
            if !lsp_now {
                self.state.lsp.stop_all_servers();
                self.lsp_status_by_server.clear();
            }
            // When toggled on, sync_active_doc_to_lsp will start the
            // server on demand for the currently active tab.
        }

        let events = self.state.lsp.poll_events();
        for ev in events {
            match ev {
                crate::lsp::LspManagerEvent::StatusChanged { server_key, status } => {
                    log::debug!("LSP status: {} → {:?}", server_key, status);
                    self.lsp_status_by_server.insert(server_key, status);
                }
                crate::lsp::LspManagerEvent::SpawnFailed {
                    server_key: _,
                    program,
                    error,
                } => {
                    let hint = crate::lsp::install_hint(&program);
                    let msg = format!("LSP: {} not found ({}). {}", program, error, hint);
                    let time = self.get_app_time();
                    self.state.show_toast(msg, time, 6.0);
                }
                crate::lsp::LspManagerEvent::Diagnostics {
                    server_key: _,
                    path,
                    diagnostics,
                } => {
                    self.state.diagnostics.set(path, diagnostics);
                }
            }
        }

        // If LSP is off, keep the map empty so the status bar does not show stale rows.
        if !self.state.settings.lsp_enabled {
            self.lsp_status_by_server.clear();
            self.state.diagnostics.clear();
            self.lsp_opened_docs.clear();
            self.lsp_doc_versions.clear();
            self.lsp_last_edit_times.clear();
            self.lsp_last_change_sent.clear();
            self.lsp_tab_server.clear();
            self.lsp_open_doc_count.clear();
            self.lsp_idle_since.clear();
        } else {
            self.sync_active_doc_to_lsp();
            self.check_lsp_idle_shutdown();
        }
    }

    /// Minimum interval between `didChange` notifications (debounce).
    const LSP_DID_CHANGE_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(300);

    /// Idle timeout for shutting down servers with no open documents.
    const LSP_IDLE_SHUTDOWN: std::time::Duration = std::time::Duration::from_secs(30);

    /// Ensure the active tab's document is opened and up-to-date with the LSP server.
    ///
    /// On-demand: if no server is running for the active file's extension, starts one.
    /// Uses `Tab::last_edit_time` to detect edits without cloning content every frame,
    /// and debounces `didChange` notifications to avoid flooding the server.
    fn sync_active_doc_to_lsp(&mut self) {
        let tab = match self.state.active_tab() {
            Some(t) => t,
            None => return,
        };
        let tab_id = tab.id;
        let path = match &tab.path {
            Some(p) => p.clone(),
            None => return,
        };

        let spec = crate::lsp::detect_lsp_server_for_path(&path);
        let server_key = match &spec {
            Some(s) => s.program.clone(),
            None => return,
        };

        let status = self
            .lsp_status_by_server
            .get(&server_key)
            .cloned()
            .unwrap_or(crate::lsp::state::ServerStatus::Disconnected);

        match &status {
            crate::lsp::state::ServerStatus::Ready => {
                // Server ready — proceed to didOpen / didChange below
            }
            crate::lsp::state::ServerStatus::Disconnected => {
                // On-demand start: spawn the server now
                self.start_lsp_server_on_demand(&server_key, spec.unwrap(), &path);
                return;
            }
            crate::lsp::state::ServerStatus::Starting
            | crate::lsp::state::ServerStatus::Initializing => {
                // Server is coming up — wait
                return;
            }
            crate::lsp::state::ServerStatus::Error(_) => {
                // Failed previously — don't auto-retry (backoff handles crashes)
                return;
            }
        }

        let norm_path = crate::lsp::normalize_lsp_path(&path);
        let uri = crate::lsp::path_to_uri(&path);

        // First-time open: send didOpen with full content (only clone here)
        if !self.lsp_opened_docs.contains(&norm_path) {
            let content = tab.materialize_text();
            let lang_id = crate::lsp::language_id_for_path(&path).to_string();
            let version = 1_i32;
            log::debug!(
                "LSP didOpen: {} → {} ({})",
                norm_path.display(),
                uri,
                lang_id
            );
            self.state
                .lsp
                .did_open(&server_key, uri, lang_id, version as i64, content);
            self.lsp_opened_docs.insert(norm_path.clone());
            self.lsp_doc_versions.insert(norm_path.clone(), version);
            self.lsp_tab_server
                .insert(tab_id, (norm_path.clone(), server_key.clone()));
            *self
                .lsp_open_doc_count
                .entry(server_key.clone())
                .or_insert(0) += 1;
            self.lsp_idle_since.remove(&server_key);
            if let Some(t) = tab.last_edit_time {
                self.lsp_last_edit_times.insert(norm_path.clone(), t);
            }
            self.lsp_last_change_sent
                .insert(norm_path, std::time::Instant::now());
            return;
        }

        // If the tab wasn't recorded yet (e.g. second tab opened same file), record it
        if !self.lsp_tab_server.contains_key(&tab_id) {
            self.lsp_tab_server
                .insert(tab_id, (norm_path.clone(), server_key.clone()));
        }

        // Check if the tab was edited since our last sync.
        let current_edit_time = tab.last_edit_time;
        let prev_edit_time = self.lsp_last_edit_times.get(&norm_path).copied();

        let needs_sync = match (current_edit_time, prev_edit_time) {
            (Some(cur), Some(prev)) => cur != prev,
            (Some(_), None) => true,
            (None, _) => false,
        };

        if !needs_sync {
            return;
        }

        // Debounce: don't send didChange more than once per interval
        let now = std::time::Instant::now();
        if let Some(last_sent) = self.lsp_last_change_sent.get(&norm_path) {
            if now.duration_since(*last_sent) < Self::LSP_DID_CHANGE_DEBOUNCE {
                return;
            }
        }

        // Content actually changed — clone and send
        let content = tab.materialize_text();
        let version = self.lsp_doc_versions.get(&norm_path).copied().unwrap_or(0) + 1;
        log::debug!(
            "LSP didChange: {} v{} ({} bytes)",
            norm_path.display(),
            version,
            content.len()
        );
        self.state
            .lsp
            .did_change(&server_key, uri, version as i64, content);
        self.lsp_doc_versions.insert(norm_path.clone(), version);
        if let Some(t) = current_edit_time {
            self.lsp_last_edit_times.insert(norm_path.clone(), t);
        }
        self.lsp_last_change_sent.insert(norm_path, now);
    }

    /// Start an LSP server on demand for the given file, applying any user overrides.
    fn start_lsp_server_on_demand(
        &self,
        server_key: &str,
        mut spec: crate::lsp::detection::LspServerSpec,
        file_path: &std::path::Path,
    ) {
        if let Some(override_path) = self.state.settings.lsp_server_overrides.get(server_key) {
            let trimmed = override_path.trim();
            if !trimmed.is_empty() {
                spec.program = trimmed.to_string();
            }
        }
        let workspace_root = self
            .state
            .workspace_root()
            .cloned()
            .or_else(|| file_path.parent().map(|p| p.to_path_buf()));
        log::info!(
            "LSP on-demand start: {} (program={}) for {}",
            server_key,
            spec.program,
            file_path.display()
        );
        self.state
            .lsp
            .start_server(server_key.to_string(), spec, workspace_root);
    }

    /// Shut down LSP servers that have had no open documents for `LSP_IDLE_SHUTDOWN`.
    fn check_lsp_idle_shutdown(&mut self) {
        let now = std::time::Instant::now();
        let expired: Vec<String> = self
            .lsp_idle_since
            .iter()
            .filter(|(_, since)| now.duration_since(**since) >= Self::LSP_IDLE_SHUTDOWN)
            .map(|(key, _)| key.clone())
            .collect();
        for key in expired {
            self.lsp_idle_since.remove(&key);
            self.lsp_open_doc_count.remove(&key);
            log::info!(
                "LSP idle shutdown: {} (no open documents for {}s)",
                key,
                Self::LSP_IDLE_SHUTDOWN.as_secs()
            );
            self.state.lsp.stop_server(&key);
            self.lsp_status_by_server
                .insert(key, crate::lsp::state::ServerStatus::Disconnected);
        }
    }

    /// Build status-bar text for LSP (compact) and optional hover detail.
    ///
    /// Only shows servers that have been started (on demand) rather than
    /// scanning the workspace for potential servers each frame.
    pub(crate) fn lsp_status_bar_text(&self) -> (String, String) {
        use crate::lsp::state::ServerStatus;

        if !self.state.settings.lsp_enabled {
            return (
                "LSP: Disabled".to_string(),
                "Language servers are disabled in Settings.".to_string(),
            );
        }

        if self.lsp_status_by_server.is_empty() {
            return (
                "LSP".to_string(),
                "No language servers running. Servers start on demand when you open a supported file.".to_string(),
            );
        }

        let mut keys: Vec<&String> = self.lsp_status_by_server.keys().collect();
        keys.sort();

        let mut parts = Vec::new();
        let mut detail = String::from("Language server status:\n");
        for key in &keys {
            let status = self
                .lsp_status_by_server
                .get(*key)
                .cloned()
                .unwrap_or(ServerStatus::Disconnected);
            let label = status.short_label();
            parts.push(format!("{}: {}", key, label));
            if let ServerStatus::Error(e) = &status {
                detail.push_str(&format!("• {} — {} ({})\n", key, label, e));
            } else {
                detail.push_str(&format!("• {} — {}\n", key, label));
            }
        }
        let summary = format!("LSP {}", parts.join(" · "));
        (summary, detail.trim_end().to_string())
    }

    /// Force an immediate session save (bypasses throttling).
    ///
    /// Use this after important state changes like opening/closing workspaces
    /// to ensure the change is persisted immediately.
    pub(crate) fn force_session_save(&mut self, ctx: Option<&egui::Context>) {
        use crate::config::save_crash_recovery_state;

        let workspace_info = if let Some(root) = self.state.workspace_root() {
            format!("Workspace({})", root.display())
        } else {
            "SingleFile".to_string()
        };
        debug!("Force session save requested: app_mode={}", workspace_info);

        if self.is_secondary_instance {
            debug!("Skipping forced session save from a --new-instance process");
            return;
        }

        if let Some(ctx) = ctx {
            self.commit_pending_rendered_edits(ctx);
        }
        let mut session_state = self.state.capture_session_state();
        session_state.clean_shutdown = false; // This is a crash recovery snapshot
        self.inject_csv_delimiters(&mut session_state);

        if save_crash_recovery_state(&session_state) {
            self.session_save_throttle.record_save();
            debug!(
                "Forced session save completed successfully: app_mode={}",
                workspace_info
            );
        } else {
            warn!("Failed to force session save: app_mode={}", workspace_info);
        }
    }

    /// Handle toggling the file tree panel visibility.
    pub(crate) fn handle_toggle_file_tree(&mut self) {
        if self.state.is_workspace_mode() {
            self.state.toggle_file_tree();
            let time = self.get_app_time();
            let msg = if self.state.should_show_file_tree() {
                t!("notification.file_tree_shown").to_string()
            } else {
                t!("notification.file_tree_hidden").to_string()
            };
            self.state.show_toast(msg, time, 1.5);
        } else {
            // Not in workspace mode - show a hint
            let time = self.get_app_time();
            self.state
                .show_toast(t!("notification.open_folder_first").to_string(), time, 2.0);
        }
    }

    /// Handle opening the quick file switcher.
    pub(crate) fn handle_quick_open(&mut self) {
        if self.state.is_workspace_mode() {
            self.quick_switcher.toggle();
        } else {
            // Not in workspace mode - show a hint
            let time = self.get_app_time();
            self.state.show_toast(
                t!("notification.open_folder_quick_open").to_string(),
                time,
                2.0,
            );
        }
    }

    /// Handle opening the search in files panel.
    pub(crate) fn handle_search_in_files(&mut self) {
        if self.state.is_workspace_mode() {
            self.search_panel.toggle();
            // Trigger search if panel is now open
            if self.search_panel.is_open() {
                if let Some(workspace) = &self.state.workspace {
                    let files = self.workspace_files_for_search(workspace);
                    self.search_panel.search(&files, &workspace.hidden_patterns);
                }
            }
        } else {
            // Not in workspace mode - show a hint
            let time = self.get_app_time();
            self.state
                .show_toast(t!("notification.open_folder_search").to_string(), time, 2.0);
        }
    }

    /// Handle navigation from a search-in-files result click.
    ///
    /// This opens the file (if not already open), scrolls to the match location,
    /// applies a transient highlight, and switches to Raw mode if necessary.
    pub(crate) fn handle_search_navigation(&mut self, target: SearchNavigationTarget) {
        let file_path = target.path.clone();

        // Open the file (or switch to existing tab)
        let time = self.get_app_time();
        let result = self.state.open_file_with_focus(
            file_path.clone(),
            true,
            Some(time),
            Some(self.viewport_file_open_window()),
        );
        match self.finalize_open_result(&file_path, result, Some(time)) {
            OpenResult::OpenedTab(_) => {
                self.pending_cjk_check = true;
                debug!(
                    "Opened file from search: {} at line {}, char offset {}",
                    file_path.display(),
                    target.line_number,
                    target.char_offset
                );

                // Get the active tab and apply navigation
                if let Some(tab) = self.state.active_tab_mut() {
                    // Switch to Raw mode if currently in Rendered mode
                    // (search results are based on raw text positions)
                    if tab.view_mode == ViewMode::Rendered {
                        tab.view_mode = ViewMode::Raw;
                        debug!("Switched to Raw mode for search navigation");
                    }

                    // Clear any existing transient highlight from previous navigations
                    tab.clear_transient_highlight();

                    // Set the transient highlight for the matched text
                    let highlight_end = target.char_offset + target.match_len;
                    tab.set_transient_highlight(target.char_offset, highlight_end);

                    // Set cursor position to the match location
                    tab.set_cursor(target.char_offset);

                    // Schedule scroll to the target line (editor will handle this)
                    self.pending_scroll_to_line = Some(target.line_number);

                    debug!(
                        "Set transient highlight at {}..{} and scroll to line {}",
                        target.char_offset, highlight_end, target.line_number
                    );
                }

                // Add to workspace recent files
                if let Some(workspace) = self.state.workspace_mut() {
                    workspace.add_recent_file(file_path);
                }
            }
            OpenResult::OpenedExternal => {
                debug!(
                    "Delegated search result to external app: {}",
                    file_path.display()
                );
            }
            OpenResult::Failed(e) => {
                warn!("Failed to open file from search: {}", e);
                self.state.show_toast(
                    t!("error.open_file_failed", error = e.to_string()).to_string(),
                    time,
                    4.0,
                );
            }
        }
    }

    /// Refresh the sidebar file tree and schedule a full file-index rebuild.
    pub(crate) fn refresh_workspace_tree(&mut self) {
        self.state.refresh_workspace();
        self.workspace_file_index.invalidate();
    }

    /// Keep the workspace file index in sync with the open folder.
    pub(crate) fn sync_workspace_file_index(&mut self) {
        if let Some(workspace) = self.state.workspace() {
            self.workspace_file_index
                .sync(&workspace.root_path, &workspace.hidden_patterns);
        } else {
            self.workspace_file_index.reset();
        }
    }

    /// Files for quick switcher / search: full index when available, tree fallback while starting.
    pub(crate) fn workspace_files_for_search(
        &self,
        workspace: &crate::workspaces::Workspace,
    ) -> Vec<PathBuf> {
        let indexed = self.workspace_file_index.files();
        if self.workspace_file_index.is_indexing() {
            if indexed.is_empty() {
                workspace.all_files()
            } else {
                indexed.to_vec()
            }
        } else if !indexed.is_empty() {
            indexed.to_vec()
        } else {
            workspace.all_files()
        }
    }

    /// Handle file watcher events from the workspace.
    pub(crate) fn handle_file_watcher_events(&mut self, ctx: &egui::Context) {
        use crate::workspaces::WorkspaceEvent;

        // Poll for new events
        self.state.poll_file_watcher();

        // Process any pending events
        let events = self.state.take_file_events();
        if events.is_empty() {
            return;
        }

        let mut need_tree_refresh = false;
        let mut modified_files: Vec<std::path::PathBuf> = Vec::new();

        for event in events {
            match event {
                WorkspaceEvent::FileCreated(path) => {
                    debug!("File created: {}", path.display());
                    need_tree_refresh = true;
                }
                WorkspaceEvent::FileDeleted(path) => {
                    debug!("File deleted: {}", path.display());
                    need_tree_refresh = true;

                    // Check if this file is open in a tab and mark it
                    for tab in self.state.tabs() {
                        if tab.path.as_ref() == Some(&path) {
                            // File was deleted externally - we could show a warning
                            // For now, just log it
                            warn!("Open file was deleted: {}", path.display());
                        }
                    }
                }
                WorkspaceEvent::FileModified(path) => {
                    debug!("File modified: {}", path.display());

                    // Notify terminal panel for watch mode
                    self.terminal_panel_state.manager.on_file_changed(&path);

                    // Check if this file is open in a tab
                    for tab in self.state.tabs() {
                        if tab.path.as_ref() == Some(&path) {
                            if self.state.consume_own_write_event(&path) {
                                debug!(
                                    "Ignoring file watcher event for own save: {}",
                                    path.display()
                                );
                            } else {
                                modified_files.push(path.clone());
                            }
                            break;
                        }
                    }
                }
                WorkspaceEvent::FileRenamed(old_path, new_path) => {
                    debug!(
                        "File renamed: {} -> {}",
                        old_path.display(),
                        new_path.display()
                    );
                    need_tree_refresh = true;
                }
                WorkspaceEvent::Error(msg) => {
                    warn!("File watcher error: {}", msg);
                }
            }
        }

        // Refresh file tree if needed
        if need_tree_refresh {
            self.refresh_workspace_tree();
            // Also request git refresh since files changed
            self.request_git_refresh();
        }

        // Reload externally modified files that are open in tabs
        if !modified_files.is_empty() {
            // Commit rendered edits before comparing `is_modified`, so an
            // un-flushed session is not treated as clean and reloaded away.
            self.commit_pending_rendered_edits(ctx);
            let time = self.get_app_time();
            let reloaded_count =
                handle_external_file_modifications(&mut self.state, &modified_files);

            // Show appropriate toast
            let msg = if reloaded_count > 0 {
                if reloaded_count == 1 {
                    let name = modified_files[0]
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("unknown");
                    t!("notification.reloaded_single", name = name).to_string()
                } else {
                    t!("notification.reloaded_multiple", count = reloaded_count).to_string()
                }
            } else if modified_files.len() == 1 {
                let name = modified_files[0]
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown");
                t!("notification.external_change_single", name = name).to_string()
            } else {
                t!(
                    "notification.external_change_multiple",
                    count = modified_files.len()
                )
                .to_string()
            };
            self.state.show_toast(msg, time, 3.0);
        }
    }

    /// Handle automatic Git status refresh.
    ///
    /// This method manages:
    /// - Refresh on window focus gained
    /// - Periodic refresh every 10 seconds when a workspace is open
    /// - Debounced refresh requests (e.g., after file save)
    pub(crate) fn handle_git_auto_refresh(&mut self, ctx: &egui::Context) {
        // Get window focus state
        let is_focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));

        // Update focus state and detect focus gained
        self.git_auto_refresh.update_focus(is_focused);

        // Check if git service is active (workspace with git repo)
        let git_active = self.state.git_service.is_open();

        // Tick the auto-refresh manager
        if self.git_auto_refresh.tick(git_active) {
            // Perform the actual refresh
            self.state.git_service.refresh_status();
            self.git_auto_refresh.mark_refreshed();
            trace!("Git status auto-refreshed");
        }
    }

    /// Request a Git status refresh.
    ///
    /// This triggers a debounced refresh - multiple rapid calls will be batched
    /// into a single refresh after a short delay (500ms).
    pub(crate) fn request_git_refresh(&mut self) {
        if self.state.git_service.is_open() {
            self.git_auto_refresh.request_refresh();
        }
    }

    /// Check if a file path has a supported image extension.
    pub(crate) fn is_supported_image(path: &std::path::Path) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .map(|ext| {
                matches!(
                    ext.to_lowercase().as_str(),
                    "png" | "jpg" | "jpeg" | "gif" | "webp"
                )
            })
            .unwrap_or(false)
    }

    /// Get the assets directory for storing dropped/pasted images.
    ///
    /// Priority:
    /// 1. Relative to the current document's directory (if document is saved)
    /// 2. Workspace root (if in workspace mode)
    ///
    /// Returns `None` for a pathless tab with no workspace (do not write CWD `assets/`).
    pub(crate) fn get_assets_dir(&self) -> Option<std::path::PathBuf> {
        let doc_path = self.state.active_tab().and_then(|t| t.path.as_deref());
        let workspace_root = self.state.workspace_root().map(|p| p.as_path());
        assets_dir_for_write(doc_path, workspace_root)
    }

    fn toast_save_document_first_for_image(&mut self) {
        let time = self.get_app_time();
        self.state
            .show_toast(t!("image_paste.save_document_first").to_string(), time, 2.5);
    }

    /// Assets directory for an image write, offering Save As when the active
    /// document has nowhere to store images yet (untitled tab, no workspace).
    ///
    /// The Save As dialog is blocking; once the tab has a path the `assets/`
    /// folder beside it is returned and the caller carries on with the paste or
    /// drop. Returns `None` after toasting `image_paste.save_document_first`
    /// when the dialog was cancelled, the save failed, or the active tab is not
    /// a saveable document.
    pub(crate) fn assets_dir_or_prompt_save(
        &mut self,
        ctx: &egui::Context,
    ) -> Option<std::path::PathBuf> {
        if let Some(assets_dir) = self.get_assets_dir() {
            return Some(assets_dir);
        }

        let is_saveable_document = self
            .state
            .active_tab()
            .map(|t| {
                !(t.is_special() || t.is_image_viewer() || t.is_pdf_viewer() || t.is_loading())
            })
            .unwrap_or(false);
        if is_saveable_document {
            self.handle_save_as_file(ctx);
            if let Some(assets_dir) = self.get_assets_dir() {
                return Some(assets_dir);
            }
        }

        self.toast_save_document_first_for_image();
        None
    }

    /// Generate a unique filename for a dropped image using timestamp.
    ///
    /// Format: YYYYMMDD-HHMMSS-originalname.ext
    pub(crate) fn generate_unique_image_filename(original_path: &std::path::Path) -> String {
        use std::time::SystemTime;

        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| {
                chrono::DateTime::<chrono::Utc>::from_timestamp(d.as_secs() as i64, 0)
                    .map(|dt| dt.format("%Y%m%d-%H%M%S").to_string())
                    .unwrap_or_else(|| "unknown".to_string())
            })
            .unwrap_or_else(|_| "unknown".to_string());

        let original_name = original_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("image");

        let extension = original_path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("png");

        format!("{}-{}.{}", timestamp, original_name, extension)
    }

    /// Handle a dropped image file by copying it to assets and inserting markdown link.
    ///
    /// Returns `Ok(true)` when markdown was inserted, `Ok(false)` when aborted
    /// (untitled tab, no workspace — toast already shown).
    pub(crate) fn handle_dropped_image(
        &mut self,
        ctx: &egui::Context,
        image_path: &std::path::Path,
    ) -> Result<bool, String> {
        let Some(assets_dir) = self.get_assets_dir() else {
            self.toast_save_document_first_for_image();
            return Ok(false);
        };

        self.flush_active_rendered_session(ctx);

        let dest_path = copy_dropped_image_to_assets(&assets_dir, image_path)?;
        let filename = dest_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image.png")
            .to_string();
        info!(
            "Copied dropped image to: {} (from {})",
            dest_path.display(),
            image_path.display()
        );

        self.insert_asset_image_markdown(ctx, &filename);
        Ok(true)
    }

    /// Save clipboard RGBA image bytes under `assets/` and insert `![](assets/…)` markdown.
    ///
    /// Encodes as PNG. Does not fetch remote URLs. Returns the written filename on success.
    ///
    /// An untitled tab with no workspace is offered Save As first; `Ok(None)`
    /// means the user declined (toast already shown) and nothing was written.
    pub(crate) fn handle_clipboard_image_paste(
        &mut self,
        ctx: &egui::Context,
        width: usize,
        height: usize,
        rgba_bytes: &[u8],
    ) -> Result<Option<String>, String> {
        let Some(assets_dir) = self.assets_dir_or_prompt_save(ctx) else {
            return Ok(None);
        };

        self.flush_active_rendered_session(ctx);

        let png_bytes = encode_rgba_to_png(width, height, rgba_bytes)?;
        let filename = Self::generate_unique_image_filename(std::path::Path::new("clipboard.png"));
        let dest_path = write_image_bytes_to_assets(&assets_dir, &filename, &png_bytes)?;
        // The write may have de-duplicated the name; link the file actually written.
        let filename = dest_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&filename)
            .to_string();
        info!("Saved clipboard image to: {}", dest_path.display());
        self.insert_asset_image_markdown(ctx, &filename);
        Ok(Some(filename))
    }

    /// Insert `![](assets/{filename})` at the active tab cursor and record undo.
    ///
    /// Uses `cursor_position` (line, col) synced from FerriteEditor rather than
    /// potentially stale `tab.cursors`.
    pub(crate) fn insert_asset_image_markdown(&mut self, ctx: &egui::Context, filename: &str) {
        self.flush_active_rendered_session(ctx);
        let Some(tab) = self.state.active_tab_mut() else {
            return;
        };

        let old_content = tab.materialize_text();
        let old_cursor = tab.cursors.primary().head;
        let (cursor_line, cursor_col) = tab.cursor_position;

        let markdown_link = markdown_image_link_for_asset(filename);
        let (new_content, new_cursor_pos) =
            insert_markdown_at_line_col(&old_content, cursor_line, cursor_col, &markdown_link);

        tab.stage_document_text(new_content);
        tab.pending_cursor_restore = Some(new_cursor_pos);
        tab.cursors
            .set_single(crate::state::Selection::cursor(new_cursor_pos));
        tab.sync_cursor_from_primary();
        tab.record_edit(old_content, old_cursor);

        debug!(
            "Inserted image link '{}' at line {} col {}",
            markdown_link, cursor_line, cursor_col
        );
    }

    /// Raise and focus the document window that owns an opened path's tab.
    ///
    /// Used after single-instance forwarding when the tab may live in a window
    /// other than the last-focused one (ISS-34).
    fn focus_owning_window_for_open_path(
        &mut self,
        ctx: &egui::Context,
        path: &Path,
        from_forwarded_ipc: bool,
    ) {
        let Some((window_id, strip_idx)) = self.state.find_tab_by_path(&path.to_path_buf()) else {
            return;
        };
        self.state.working_window_id = window_id;
        self.state.set_focused_window(window_id);
        let Some(tab_id) = self
            .state
            .window_by_id(window_id)
            .and_then(|w| w.tab_ids.get(strip_idx).copied())
        else {
            return;
        };
        if let Some(tab) = self.state.tab_by_id_mut(tab_id) {
            tab.needs_focus = true;
        }
        let viewport_id = viewport_for_tab(&self.state.windows, tab_id);
        self.focus_document_viewport(ctx, viewport_id);
        if from_forwarded_ipc {
            #[cfg(all(unix, not(target_os = "macos")))]
            {
                self.pending_forwarded_open_viewport = Some(viewport_id);
            }
        }
    }

    /// Open filesystem paths in the last-focused document window.
    ///
    /// Shared by single-instance IPC and macOS warm Open With delivery.
    fn open_os_paths_in_focused_window(
        &mut self,
        ctx: &egui::Context,
        paths: Vec<PathBuf>,
        source: &str,
    ) {
        if paths.is_empty() {
            return;
        }

        info!("Received {} path(s) from {}", paths.len(), source);

        let target_window = self.focused_file_open_window();
        let from_forwarded_ipc = source == "secondary instance";

        let time = self.get_app_time();
        let mut opened = 0;

        for path in paths {
            if path.is_dir() {
                info!("Opening workspace from {}: {}", source, path.display());
                match self.state.open_workspace(path.clone()) {
                    Ok(_) => {
                        let folder_name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("folder");
                        self.state.show_toast(
                            t!("notification.opened_workspace", name = folder_name).to_string(),
                            time,
                            2.5,
                        );
                        self.focus_document_window(ctx, target_window);
                        self.force_session_save(Some(ctx));
                    }
                    Err(e) => {
                        warn!("Failed to open workspace from {}: {}", source, e);
                    }
                }
            } else if path.is_file() {
                match self.open_file_smart_in_window(
                    path.clone(),
                    true,
                    Some(time),
                    Some(target_window),
                ) {
                    OpenResult::OpenedTab(tab_index) => {
                        self.pending_cjk_check = true;
                        self.focus_owning_window_for_open_path(ctx, &path, from_forwarded_ipc);
                        let owner_window = self
                            .state
                            .find_tab_by_path(&path)
                            .map(|(w, _)| w)
                            .unwrap_or(target_window);
                        if !self
                            .state
                            .tab_in_window(owner_window, tab_index)
                            .map(|t| t.is_loading())
                            .unwrap_or(false)
                        {
                            self.check_auto_save_recovery_in_window(owner_window, tab_index);
                        }
                        opened += 1;
                        debug!("Opened file from {}: {}", source, path.display());
                    }
                    OpenResult::OpenedExternal => {
                        opened += 1;
                        debug!("Delegated file from {}: {}", source, path.display());
                    }
                    OpenResult::Failed(e) => {
                        warn!("Failed to open file from {}: {}", source, e);
                    }
                }
            } else {
                warn!("Path from {} does not exist: {}", source, path.display());
            }
        }

        if opened > 0 {
            let msg = if opened == 1 {
                t!("notification.opened_external_single").to_string()
            } else {
                t!("notification.opened_external_multiple", count = opened).to_string()
            };
            self.state.show_toast(msg, time, 2.5);
        }
    }

    /// Handle file paths received from secondary Ferrite instances.
    ///
    /// When the user double-clicks a file in the OS while Ferrite is already running,
    /// the second process forwards the path here via the single-instance TCP protocol.
    /// This opens the file as a new tab and brings the window to the front.
    pub(crate) fn handle_instance_paths(&mut self, ctx: &egui::Context) {
        let messages = match &self.instance_listener {
            Some(listener) => {
                // Ensure the background accept thread can wake us up immediately.
                // This is cheap (just an Arc clone check) when already set.
                listener.set_repaint_ctx(ctx.clone());
                listener.poll()
            }
            None => return,
        };

        if messages.is_empty() {
            return;
        }

        for message in messages {
            if message.focus_only && message.paths.is_empty() {
                info!("Focus-only request from secondary instance");
                let window_id = self.focused_file_open_window();
                self.state.set_focused_window(window_id);
                self.focus_document_window(ctx, window_id);
                continue;
            }

            if message.paths.is_empty() {
                continue;
            }

            let focus_only = message.focus_only;
            let last_path = message.paths.last().cloned();
            self.open_os_paths_in_focused_window(ctx, message.paths, "secondary instance");

            if focus_only {
                if let Some(path) = last_path {
                    self.focus_owning_window_for_open_path(ctx, &path, true);
                }
            }
        }
    }

    /// Drain macOS Finder Open With paths queued while Ferrite is already running.
    ///
    /// Cold-launch paths are opened via `open_initial_paths` in `main`; warm opens
    /// arrive through the Carbon AE handler or injected `application:openURLs:`.
    pub(crate) fn handle_macos_open_paths(&mut self, ctx: &egui::Context) {
        let paths = crate::platform::take_opened_files();
        self.open_os_paths_in_focused_window(ctx, paths, "macOS Open With");
    }

    /// Handle files/folders dropped onto a document window viewport.
    pub(crate) fn handle_dropped_files(
        &mut self,
        ctx: &egui::Context,
        target_window: crate::state::WindowId,
    ) {
        let dropped_files: Vec<std::path::PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });

        if dropped_files.is_empty() {
            return;
        }

        // Categorize dropped items
        let mut folders: Vec<std::path::PathBuf> = Vec::new();
        let mut images: Vec<std::path::PathBuf> = Vec::new();
        let mut documents: Vec<std::path::PathBuf> = Vec::new();

        for path in dropped_files {
            if path.is_dir() {
                folders.push(path);
            } else if path.is_file() {
                if Self::is_supported_image(&path) {
                    images.push(path);
                } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    if is_supported_dropped_document_ext(ext) {
                        documents.push(path);
                    }
                }
            }
        }

        // Priority 1: If a folder was dropped, open it as a workspace
        if let Some(folder) = folders.into_iter().next() {
            info!("Opening dropped folder as workspace: {}", folder.display());
            let folder_path = folder.clone();
            match self.state.open_workspace(folder.clone()) {
                Ok(_) => {
                    let time = self.get_app_time();
                    let folder_name = folder
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("folder");
                    self.state.show_toast(
                        t!("notification.opened_workspace", name = folder_name).to_string(),
                        time,
                        2.5,
                    );

                    // Auto-load terminal layout if enabled
                    if self.state.settings.terminal_auto_load_layout {
                        let layout_path = folder_path.join("terminal_layout.json");
                        if layout_path.exists() {
                            if let Ok(json) = std::fs::read_to_string(layout_path) {
                                if let Ok(workspace) =
                                    serde_json::from_str::<crate::terminal::SavedWorkspace>(&json)
                                {
                                    match self
                                        .terminal_panel_state
                                        .manager
                                        .load_workspace(workspace)
                                    {
                                        Ok(fws) => {
                                            self.terminal_panel_state.floating_windows.clear();
                                            for (layout, title, pos, size) in fws {
                                                let leaf = layout.first_leaf();
                                                let id = egui::ViewportId::from_hash_of(
                                                    egui::Id::new("floating_term").with(leaf),
                                                );
                                                self.terminal_panel_state.floating_windows.push(
                                                    crate::ui::FloatingWindow {
                                                        id,
                                                        layout,
                                                        title,
                                                        pos: pos.map(|(x, y)| egui::pos2(x, y)),
                                                        size: egui::vec2(size.0, size.1),
                                                        first_frame: true,
                                                    },
                                                );
                                            }
                                            info!(
                                                "Auto-loaded terminal layout from workspace root"
                                            );
                                        }
                                        Err(e) => {
                                            warn!("Failed to auto-load terminal layout: {}", e)
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Immediately save session to persist the workspace path
                    self.force_session_save(Some(ctx));
                }
                Err(e) => {
                    warn!("Failed to open workspace: {}", e);
                    self.state.show_error(
                        t!("error.open_workspace_failed", error = e.to_string()).to_string(),
                    );
                }
            }
            return; // Prioritize folder over files
        }

        // Priority 2: Handle images (copy to assets and insert markdown links)
        // An untitled tab with no workspace is offered Save As once for the whole
        // batch — prompting per image would reopen the dialog after a cancel.
        if !images.is_empty() && self.assets_dir_or_prompt_save(ctx).is_none() {
            images.clear();
        }
        let mut images_inserted = 0;
        for image_path in images {
            match self.handle_dropped_image(ctx, &image_path) {
                Ok(true) => {
                    images_inserted += 1;
                }
                Ok(false) => {}
                Err(e) => {
                    warn!("Failed to handle dropped image: {}", e);
                    self.state
                        .show_error(t!("error.image_failed", error = e.to_string()).to_string());
                }
            }
        }

        if images_inserted > 0 {
            let time = self.get_app_time();
            let msg = if images_inserted == 1 {
                t!("notification.image_added").to_string()
            } else {
                t!("notification.images_added", count = images_inserted).to_string()
            };
            self.state.show_toast(msg, time, 2.5);
        }

        // Priority 3: Open document files in tabs
        let time = self.get_app_time();
        for file in documents {
            match self.open_file_smart_in_window(
                file.clone(),
                true,
                Some(time),
                Some(target_window),
            ) {
                OpenResult::OpenedTab(_) => {
                    self.pending_cjk_check = true;
                    debug!("Opened dropped file: {}", file.display());
                    if let Some(workspace) = self.state.workspace_mut() {
                        workspace.add_recent_file(file);
                    }
                }
                OpenResult::OpenedExternal => {
                    debug!("Delegated dropped file: {}", file.display());
                }
                OpenResult::Failed(e) => {
                    warn!("Failed to open dropped file: {}", e);
                    self.state.show_toast(
                        t!("error.open_file_failed", error = e.to_string()).to_string(),
                        time,
                        4.0,
                    );
                }
            }
        }
    }

    /// Handle file tree context menu actions.
    pub(crate) fn handle_file_tree_context_action(&mut self, action: FileTreeContextAction) {
        match action {
            FileTreeContextAction::NewFile(parent_path) => {
                self.file_operation_dialog = Some(FileOperationDialog::new_file(parent_path));
            }
            FileTreeContextAction::NewFolder(parent_path) => {
                self.file_operation_dialog = Some(FileOperationDialog::new_folder(parent_path));
            }
            FileTreeContextAction::Rename(path) => {
                self.file_operation_dialog = Some(FileOperationDialog::rename(path));
            }
            FileTreeContextAction::Delete(path) => {
                self.file_operation_dialog = Some(FileOperationDialog::delete(path));
            }
            FileTreeContextAction::OpenWithSystemDefault(path) => {
                let time = self.get_app_time();
                complete_external_file_open(&mut self.state, &path, time);
            }
            FileTreeContextAction::RevealInExplorer(path) => {
                // Open the file's parent folder in the system file explorer
                let folder = if path.is_dir() {
                    path.clone()
                } else {
                    path.parent().map(|p| p.to_path_buf()).unwrap_or(path)
                };

                if let Err(e) = open_in_file_manager(&folder) {
                    warn!("Failed to reveal in explorer: {}", e);
                    self.state
                        .show_error(t!("error.explorer_failed", error = e.to_string()).to_string());
                } else {
                    debug!("Revealed in explorer: {}", folder.display());
                }
            }
            FileTreeContextAction::Refresh => {
                self.refresh_workspace_tree();
                let time = self.get_app_time();
                self.state.show_toast(
                    t!("notification.file_tree_refreshed").to_string(),
                    time,
                    1.5,
                );
            }
        }
    }

    /// Handle creating a new file.
    pub(crate) fn handle_create_file(&mut self, path: std::path::PathBuf) {
        use std::fs::File;
        use std::io::Write;

        // Create the file with default markdown content
        let default_content = format!(
            "# {}\n\n",
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Untitled")
        );

        match File::create(&path) {
            Ok(mut file) => {
                if let Err(e) = file.write_all(default_content.as_bytes()) {
                    warn!("Failed to write to new file: {}", e);
                    self.state
                        .show_error(t!("error.write_failed", error = e.to_string()).to_string());
                    return;
                }

                info!("Created new file: {}", path.display());
                let time = self.get_app_time();
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
                self.state.show_toast(
                    t!("notification.created", name = name).to_string(),
                    time,
                    2.0,
                );

                // Refresh file tree
                self.refresh_workspace_tree();

                // Open the new file in a tab
                let time = self.get_app_time();
                let result = self.state.open_file_with_focus(
                    path.clone(),
                    true,
                    Some(time),
                    Some(self.viewport_file_open_window()),
                );
                match self.finalize_open_result(&path, result, Some(time)) {
                    OpenResult::OpenedTab(_) => {
                        self.pending_cjk_check = true;
                    }
                    OpenResult::OpenedExternal => {}
                    OpenResult::Failed(e) => {
                        warn!("Failed to open new file: {}", e);
                    }
                }
            }
            Err(e) => {
                warn!("Failed to create file: {}", e);
                self.state
                    .show_error(t!("error.create_file_failed", error = e.to_string()).to_string());
            }
        }
    }

    /// Handle creating a new folder.
    pub(crate) fn handle_create_folder(&mut self, path: std::path::PathBuf) {
        match std::fs::create_dir(&path) {
            Ok(_) => {
                info!("Created new folder: {}", path.display());
                let time = self.get_app_time();
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("folder");
                self.state.show_toast(
                    t!("notification.created", name = name).to_string(),
                    time,
                    2.0,
                );

                // Refresh file tree
                self.refresh_workspace_tree();
            }
            Err(e) => {
                warn!("Failed to create folder: {}", e);
                self.state.show_error(
                    t!("error.create_folder_failed", error = e.to_string()).to_string(),
                );
            }
        }
    }

    /// Handle renaming a file or folder.
    pub(crate) fn handle_rename_file(
        &mut self,
        old_path: std::path::PathBuf,
        new_path: std::path::PathBuf,
    ) {
        match std::fs::rename(&old_path, &new_path) {
            Ok(_) => {
                info!("Renamed: {} -> {}", old_path.display(), new_path.display());
                let time = self.get_app_time();
                let new_name = new_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("item");
                self.state.show_toast(
                    t!("notification.renamed_to", name = new_name).to_string(),
                    time,
                    2.0,
                );

                // Update any open tabs with the old path
                for i in 0..self.state.tab_count() {
                    if let Some(tab) = self.state.tab_mut(i) {
                        if tab.path.as_ref() == Some(&old_path) {
                            tab.path = Some(new_path.clone());
                            break;
                        }
                    }
                }

                // Refresh file tree
                self.refresh_workspace_tree();
            }
            Err(e) => {
                warn!("Failed to rename: {}", e);
                self.state
                    .show_error(t!("error.rename_failed", error = e.to_string()).to_string());
            }
        }
    }

    /// Handle deleting a file or folder.
    ///
    /// # Parameters
    /// - `path` - Path to the file or folder to delete
    /// - `ctx` - Optional egui Context for cleaning up tab state memory
    pub(crate) fn handle_delete_file(
        &mut self,
        path: std::path::PathBuf,
        ctx: Option<&egui::Context>,
    ) {
        let is_dir = path.is_dir();
        let result = if is_dir {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };

        match result {
            Ok(_) => {
                info!("Deleted: {}", path.display());
                let time = self.get_app_time();
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("item");
                self.state.show_toast(
                    t!("notification.deleted", name = name).to_string(),
                    time,
                    2.0,
                );

                // Close any tabs with this path
                // Collect both index and tab_id for cleanup after closing
                let tabs_to_close: Vec<(usize, usize)> = self
                    .state
                    .tabs()
                    .iter()
                    .enumerate()
                    .filter(|(_, tab)| {
                        if let Some(tab_path) = &tab.path {
                            tab_path == &path || tab_path.starts_with(&path)
                        } else {
                            false
                        }
                    })
                    .map(|(i, tab)| (i, tab.id))
                    .collect();

                // Close tabs in reverse order to maintain indices
                for &(index, tab_id) in tabs_to_close.iter().rev() {
                    if let Some(ctx) = ctx {
                        self.flush_tab_rendered_session(ctx, tab_id);
                    }
                    self.state.close_tab(index);
                    self.cleanup_tab_state(tab_id, ctx);
                }

                // Refresh file tree
                self.refresh_workspace_tree();
            }
            Err(e) => {
                warn!("Failed to delete: {}", e);
                self.state
                    .show_error(t!("error.delete_failed", error = e.to_string()).to_string());
            }
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Wikilink Navigation
    // ─────────────────────────────────────────────────────────────────────────

    /// Navigate to a wikilink target by resolving it to a file path and opening it.
    ///
    /// Resolution order:
    /// 1. Relative to the current file's directory (with and without `.md`)
    /// 2. Relative to the workspace root (if in workspace mode)
    /// 3. If not found, show an error toast
    pub(crate) fn navigate_wikilink(&mut self, target: &str) {
        let current_dir = self
            .state
            .active_tab()
            .and_then(|tab| tab.path.as_ref())
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf());

        let workspace_root = self.state.workspace_root().cloned();

        // Build candidate paths
        let resolved =
            resolve_wikilink_target(target, current_dir.as_deref(), workspace_root.as_deref());

        match resolved {
            Some(path) => {
                info!("Wikilink [[{}]] resolved to: {}", target, path.display());
                let time = self.get_app_time();
                let target_window = self.viewport_file_open_window();
                let result = self.state.open_file_with_focus(
                    path.clone(),
                    true,
                    Some(time),
                    Some(target_window),
                );
                match self.finalize_open_result(&path, result, Some(time)) {
                    OpenResult::OpenedTab(tab_index) => {
                        self.pending_cjk_check = true;
                        self.state.set_focused_window(target_window);
                        self.check_auto_save_recovery_in_window(target_window, tab_index);
                        debug!("Opened wikilink target in tab {}", tab_index);
                    }
                    OpenResult::OpenedExternal => {
                        debug!(
                            "Delegated wikilink target to external app: {}",
                            path.display()
                        );
                    }
                    OpenResult::Failed(e) => {
                        warn!("Failed to open wikilink target '{}': {}", target, e);
                        self.state.show_toast(
                            t!(
                                "notification.wikilink_open_failed",
                                target = target,
                                error = e.to_string()
                            )
                            .to_string(),
                            time,
                            3.0,
                        );
                    }
                }
            }
            None => {
                warn!("Wikilink target '{}' not found", target);
                let time = self.get_app_time();
                self.state.show_toast(
                    t!("notification.wikilink_not_found", target = target).to_string(),
                    time,
                    3.0,
                );
            }
        }
    }
}

impl FerriteApp {
    /// Show a portal error dialog with installation instructions for the user's distro.
    ///
    /// This is called when a file dialog fails on Linux desktops like Hyprland
    /// that require xdg-desktop-portal but don't have it properly configured.
    pub(crate) fn show_portal_error_dialog(
        &mut self,
        desktop_env: Option<String>,
        operation: &str,
    ) {
        let (cmd, packages) = portal_install_instructions(desktop_env.as_deref());
        let packages_str = packages.join(" ");
        let full_cmd = format!("{} {}", cmd, packages_str);

        let desktop_name = desktop_env.as_deref().unwrap_or("your Linux desktop");

        let message = format!(
            "File {operation} dialog failed.\n\n\
            {desktop_name} requires xdg-desktop-portal for file dialogs.\n\n\
            To fix this, install the portal packages:\n\n\
            {full_cmd}",
        );

        log::warn!(
            "Showing portal error dialog for {}: {}",
            desktop_name,
            message
        );
        self.state.show_portal_error(message, full_cmd);
    }
}

/// Resolve a wikilink target string to a file path.
///
/// Tries these candidates in order:
/// 1. `{current_dir}/{target}` (exact)
/// 2. `{current_dir}/{target}.md`
/// 3. `{workspace_root}/{target}` (exact)
/// 4. `{workspace_root}/{target}.md`
/// 5. Recursive search in workspace for `{target}.md` (same-folder-first, shortest path)
///
/// Returns the first existing path found, or `None`.
fn resolve_wikilink_target(
    target: &str,
    current_dir: Option<&Path>,
    workspace_root: Option<&Path>,
) -> Option<PathBuf> {
    // Normalize the target: trim whitespace
    let target = target.trim();
    if target.is_empty() {
        return None;
    }

    // Helper: check exact path and path with .md extension
    let check_with_md = |dir: &Path| -> Option<PathBuf> {
        // Exact match first
        let exact = dir.join(target);
        if exact.is_file() {
            return Some(exact);
        }
        // With .md extension (only if target doesn't already end with .md)
        if !target.to_lowercase().ends_with(".md") {
            let with_md = dir.join(format!("{}.md", target));
            if with_md.is_file() {
                return Some(with_md);
            }
        }
        None
    };

    // 1. Relative to current file's directory
    if let Some(dir) = current_dir {
        if let Some(found) = check_with_md(dir) {
            return Some(found);
        }
    }

    // 2. Relative to workspace root
    if let Some(root) = workspace_root {
        if let Some(found) = check_with_md(root) {
            return Some(found);
        }

        // 3. Recursive search in workspace for matching file
        // Build the expected filename
        let filename_md = if target.to_lowercase().ends_with(".md") {
            target.to_string()
        } else {
            format!("{}.md", target)
        };
        let filename_lower = filename_md.to_lowercase();

        // Walk the workspace looking for the file
        let mut candidates: Vec<PathBuf> = Vec::new();
        collect_matching_files(root, &filename_lower, &mut candidates);

        if !candidates.is_empty() {
            // Tie-breaking: prefer same folder, then shortest path
            candidates.sort_by(|a, b| {
                let a_same_dir = current_dir.map_or(false, |d| a.parent() == Some(d));
                let b_same_dir = current_dir.map_or(false, |d| b.parent() == Some(d));
                // Same-folder first
                b_same_dir.cmp(&a_same_dir).then_with(|| {
                    // Shorter path wins
                    a.components().count().cmp(&b.components().count())
                })
            });
            return Some(candidates.into_iter().next().unwrap());
        }
    }

    None
}

/// Recursively collect files matching a given lowercase filename.
fn collect_matching_files(dir: &Path, filename_lower: &str, results: &mut Vec<PathBuf>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            // Skip hidden directories and common non-content dirs
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.starts_with('.') || name == "node_modules" || name == "target" {
                    continue;
                }
            }
            collect_matching_files(&path, filename_lower, results);
        } else if path.is_file() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.to_lowercase() == filename_lower {
                    results.push(path);
                }
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Local image assets helpers (drag-drop + clipboard paste)
// ─────────────────────────────────────────────────────────────────────────────

/// Create the assets directory if missing.
pub(crate) fn ensure_assets_dir(assets_dir: &Path) -> Result<(), String> {
    if !assets_dir.exists() {
        std::fs::create_dir_all(assets_dir).map_err(|e| {
            format!(
                "Failed to create assets directory '{}': {}",
                assets_dir.display(),
                e
            )
        })?;
        info!("Created assets directory: {}", assets_dir.display());
    }
    Ok(())
}

/// Write image bytes under `assets_dir` with the given filename.
pub(crate) fn write_image_bytes_to_assets(
    assets_dir: &Path,
    filename: &str,
    bytes: &[u8],
) -> Result<PathBuf, String> {
    ensure_assets_dir(assets_dir)?;
    let dest_path = unique_asset_dest_path(assets_dir, filename);
    std::fs::write(&dest_path, bytes)
        .map_err(|e| format!("Failed to write image to '{}': {}", dest_path.display(), e))?;
    Ok(dest_path)
}

/// Copy a dropped image into `assets_dir` without clobbering an existing file.
/// Returns the destination path (filename may have a `-N` suffix).
pub(crate) fn copy_dropped_image_to_assets(
    assets_dir: &Path,
    image_path: &Path,
) -> Result<PathBuf, String> {
    ensure_assets_dir(assets_dir)?;
    let filename = FerriteApp::generate_unique_image_filename(image_path);
    let dest_path = unique_asset_dest_path(assets_dir, &filename);
    std::fs::copy(image_path, &dest_path)
        .map_err(|e| format!("Failed to copy image to '{}': {}", dest_path.display(), e))?;
    Ok(dest_path)
}

/// Non-clobbering destination path: appends `-1`, `-2`, … before the extension
/// while the name is taken. Timestamped names collide when two images are
/// pasted within the same second — silently overwriting the first PNG.
pub(crate) fn unique_asset_dest_path(assets_dir: &Path, filename: &str) -> PathBuf {
    let candidate = assets_dir.join(filename);
    if !candidate.exists() {
        return candidate;
    }
    let stem = Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("image");
    let ext = Path::new(filename)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("png");
    for n in 1..1000u32 {
        let candidate = assets_dir.join(format!("{stem}-{n}.{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    assets_dir.join(filename)
}

/// Encode raw RGBA8 pixels to PNG bytes (clipboard image path).
pub(crate) fn encode_rgba_to_png(
    width: usize,
    height: usize,
    rgba_bytes: &[u8],
) -> Result<Vec<u8>, String> {
    let expected = width
        .checked_mul(height)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| "Image dimensions overflow".to_string())?;
    if rgba_bytes.len() != expected {
        return Err(format!(
            "RGBA byte length mismatch: got {}, expected {} ({}x{})",
            rgba_bytes.len(),
            expected,
            width,
            height
        ));
    }
    if width == 0 || height == 0 {
        return Err("Image has zero width or height".to_string());
    }

    let img = image::RgbaImage::from_raw(width as u32, height as u32, rgba_bytes.to_vec())
        .ok_or_else(|| "Failed to create RGBA image buffer".to_string())?;

    let mut png_bytes = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut png_bytes);
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut cursor, image::ImageFormat::Png)
        .map_err(|e| format!("Failed to encode PNG: {}", e))?;
    Ok(png_bytes)
}

/// Markdown image link for a file under `./assets/`.
pub(crate) fn markdown_image_link_for_asset(filename: &str) -> String {
    format!("![](assets/{})", filename)
}

/// Insert `insert` at the given line/column in `content`.
///
/// `cursor_col` is a **character** column (as stored in `tab.cursor_position`),
/// converted to a byte offset per line so multi-byte text cannot cause a
/// mid-codepoint `insert_str` panic.
///
/// Returns `(new_content, new_cursor_char_pos)` where the cursor sits after the insert.
pub(crate) fn insert_markdown_at_line_col(
    content: &str,
    cursor_line: usize,
    cursor_col: usize,
    insert: &str,
) -> (String, usize) {
    let cursor_byte = char_index_to_byte_index(
        content,
        rope_line_col_to_char_index(content, cursor_line, cursor_col),
    );

    let mut new_content = content.to_string();
    new_content.insert_str(cursor_byte, insert);

    let cursor_char_pos = new_content[..cursor_byte].chars().count();
    let new_cursor_pos = cursor_char_pos + insert.chars().count();
    (new_content, new_cursor_pos)
}

/// Save clipboard RGBA pixels as PNG under `assets_dir` and return `(filename, markdown)`.
///
/// Pure helper for unit tests and non-app call sites (e.g. raw editor context menu).
pub(crate) fn save_clipboard_rgba_to_assets(
    assets_dir: &Path,
    width: usize,
    height: usize,
    rgba_bytes: &[u8],
    filename: &str,
) -> Result<(String, String), String> {
    let png_bytes = encode_rgba_to_png(width, height, rgba_bytes)?;
    let dest_path = write_image_bytes_to_assets(assets_dir, filename, &png_bytes)?;
    // The write may have de-duplicated the name; link the file actually written.
    let final_name = dest_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(filename)
        .to_string();
    let markdown = markdown_image_link_for_asset(&final_name);
    Ok((final_name, markdown))
}

#[cfg(test)]
mod image_assets_tests {
    use super::*;
    use image::GenericImageView;

    #[test]
    fn encode_rgba_to_png_roundtrips_dimensions() {
        // 2x1: red + green pixels
        let rgba = [
            255, 0, 0, 255, //
            0, 255, 0, 255,
        ];
        let png = encode_rgba_to_png(2, 1, &rgba).expect("encode");
        let img = image::load_from_memory(&png).expect("decode");
        assert_eq!(img.dimensions(), (2, 1));
    }

    #[test]
    fn encode_rgba_to_png_rejects_length_mismatch() {
        let err = encode_rgba_to_png(2, 2, &[0u8; 4]).unwrap_err();
        assert!(err.contains("mismatch"));
    }

    #[test]
    fn save_clipboard_rgba_writes_under_assets_and_markdown() {
        let dir = tempfile::tempdir().expect("tempdir");
        let assets = dir.path().join("assets");
        let rgba = [0u8, 0, 255, 255]; // 1x1 blue
        let filename = "20260101-120000-clipboard.png";
        let (written_name, markdown) =
            save_clipboard_rgba_to_assets(&assets, 1, 1, &rgba, filename).expect("save");

        assert_eq!(written_name, filename);
        assert_eq!(markdown, "![](assets/20260101-120000-clipboard.png)");
        let path = assets.join(filename);
        assert!(path.is_file(), "expected file at {}", path.display());
        let bytes = std::fs::read(&path).expect("read");
        assert!(!bytes.is_empty());
        let img = image::load_from_memory(&bytes).expect("png decode");
        assert_eq!(img.dimensions(), (1, 1));
    }

    #[test]
    fn asset_timestamp_format_valid_civil_date() {
        use chrono::{TimeZone, Utc};
        // 2026-12-31 23:59:59 UTC
        let dt = Utc.with_ymd_and_hms(2026, 12, 31, 23, 59, 59).unwrap();
        let formatted = dt.format("%Y%m%d-%H%M%S").to_string();
        assert_eq!(formatted, "20261231-235959");
        // Leap day 2024-02-29
        let leap = Utc.with_ymd_and_hms(2024, 2, 29, 0, 0, 0).unwrap();
        let leap_fmt = leap.format("%Y%m%d-%H%M%S").to_string();
        assert_eq!(leap_fmt, "20240229-000000");
    }

    #[test]
    fn insert_markdown_at_line_col_inserts_and_places_cursor() {
        let content = "hello\nworld";
        let insert = "![](assets/x.png)";
        let (new_content, cursor) = insert_markdown_at_line_col(content, 1, 0, insert);
        assert_eq!(new_content, "hello\n![](assets/x.png)world");
        assert_eq!(cursor, "hello\n".chars().count() + insert.chars().count());
    }

    #[test]
    fn insert_markdown_at_line_col_multibyte_no_panic() {
        // cursor_col is a char column; with CJK/emoji before the caret a byte
        // interpretation would panic on a char boundary (regression: #164 paste crash).
        let content = "日本語テキスト\nsecond";
        let insert = "![](assets/x.png)";
        let (new_content, cursor) = insert_markdown_at_line_col(content, 0, 3, insert);
        assert_eq!(new_content, "日本語![](assets/x.png)テキスト\nsecond");
        assert_eq!(cursor, 3 + insert.chars().count());

        // Column past end of a multi-byte line clamps to line end.
        let (clamped, _) = insert_markdown_at_line_col("éé\nx", 0, 99, "@");
        assert_eq!(clamped, "éé@\nx");
    }

    #[test]
    fn markdown_image_link_for_asset_format() {
        assert_eq!(
            markdown_image_link_for_asset("photo.png"),
            "![](assets/photo.png)"
        );
    }

    #[test]
    fn unique_asset_dest_path_used_by_drop_yields_distinct_names() {
        let dir = tempfile::tempdir().expect("tempdir");
        let assets = dir.path().join("assets");
        let src = dir.path().join("photo.png");
        let png: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        std::fs::write(&src, png).expect("write source");

        let first = copy_dropped_image_to_assets(&assets, &src).expect("first drop");
        let second = copy_dropped_image_to_assets(&assets, &src).expect("second drop");
        assert_ne!(
            first.file_name(),
            second.file_name(),
            "two same-name drops must not clobber"
        );
        assert!(first.is_file() && second.is_file());
        assert_eq!(first.parent(), Some(assets.as_path()));
        assert_eq!(second.parent(), Some(assets.as_path()));
    }

    #[test]
    fn untitled_without_workspace_does_not_write_cwd_assets() {
        use crate::path_utils::assets_dir_for_paths;

        let prev = std::env::current_dir().expect("cwd");
        let dir = tempfile::tempdir().expect("tempdir");
        std::env::set_current_dir(dir.path()).expect("chdir");

        assert!(
            assets_dir_for_write(None, None).is_none(),
            "untitled + no workspace must not expose a write path"
        );
        let cwd_assets = assets_dir_for_paths(None, None);
        assert_eq!(cwd_assets, PathBuf::from("assets"));
        assert!(
            !dir.path().join("assets").exists(),
            "CWD assets/ must not be created for untitled tabs"
        );

        let _ = std::env::set_current_dir(prev);
    }

    #[test]
    fn dropped_image_copy_resolves_for_rendered_preview() {
        use crate::path_utils::{
            assets_dir_for_paths, canonicalize_or_normalize, resolve_local_image_path,
        };

        let dir = tempfile::tempdir().expect("tempdir");
        let doc_dir = dir.path().join("notes");
        std::fs::create_dir_all(&doc_dir).expect("mkdir notes");
        let doc_path = doc_dir.join("readme.md");
        std::fs::write(&doc_path, "# doc").expect("write md");

        let src = dir.path().join("source.png");
        let png: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        std::fs::write(&src, png).expect("write source png");

        let filename = "20260101-120000-photo.png";
        let assets_dir = assets_dir_for_paths(Some(&doc_path), None);
        ensure_assets_dir(&assets_dir).expect("assets dir");
        std::fs::copy(&src, assets_dir.join(filename)).expect("copy to assets");

        let markdown = markdown_image_link_for_asset(filename);
        assert_eq!(markdown, "![](assets/20260101-120000-photo.png)");

        let resolved =
            resolve_local_image_path(&format!("assets/{filename}"), doc_path.parent(), None)
                .expect("rendered preview path");
        assert_eq!(
            resolved,
            canonicalize_or_normalize(&assets_dir.join(filename))
        );
    }
}

#[cfg(test)]
mod file_watcher_tests {
    use super::handle_external_file_modifications;
    use crate::config::Settings;
    use crate::state::{AppState, OpenResult};
    use std::path::PathBuf;

    fn state_with_saved_tab(dir: &std::path::Path, content: &str) -> (AppState, usize, PathBuf) {
        let path = dir.join("watcher-tab.md");
        std::fs::write(&path, b"initial").expect("write");
        let mut state = AppState::with_settings(Settings::default());
        let strip_idx = match state.open_file(path.clone(), None) {
            OpenResult::OpenedTab(idx) => idx,
            other => panic!("expected opened tab, got {:?}", other),
        };
        let tab_id = state.tab(strip_idx).expect("tab").id;
        state
            .tab_mut(strip_idx)
            .expect("tab mut")
            .set_content(content.to_string());
        (state, tab_id, path)
    }

    #[test]
    fn save_then_watcher_event_skips_external_reload() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (mut state, tab_id, path) = state_with_saved_tab(dir.path(), "edited in buffer");

        state.save_tab_by_id(tab_id).expect("save");
        assert!(!state.tab_by_id(tab_id).unwrap().is_modified());

        // Same filtering as `handle_file_watcher_events` before reload.
        let modified_files = if state.consume_own_write_event(&path) {
            Vec::new()
        } else {
            vec![path.clone()]
        };
        assert!(
            modified_files.is_empty(),
            "save must register a matching own-write signature"
        );

        let reloaded = handle_external_file_modifications(&mut state, &modified_files);
        assert_eq!(reloaded, 0, "own save must not reload the tab");
        assert_eq!(
            state.tab_by_id(tab_id).unwrap().materialize_text(),
            "edited in buffer"
        );
    }

    #[test]
    fn external_change_after_own_write_consumed_still_reloads() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (mut state, tab_id, path) = state_with_saved_tab(dir.path(), "v1");

        state.save_tab_by_id(tab_id).expect("save");
        assert!(state.consume_own_write_event(&path));

        std::fs::write(&path, b"external v2").expect("external write");

        let reloaded = handle_external_file_modifications(&mut state, &[path]);
        assert_eq!(reloaded, 1);
        assert_eq!(
            state.tab_by_id(tab_id).unwrap().materialize_text(),
            "external v2"
        );
    }

    #[test]
    fn dropped_document_ext_includes_jsonc() {
        use super::is_supported_dropped_document_ext;

        assert!(is_supported_dropped_document_ext("json"));
        assert!(is_supported_dropped_document_ext("jsonc"));
        assert!(is_supported_dropped_document_ext("JSONC"));
        assert!(!is_supported_dropped_document_ext("exe"));
    }
}

fn is_supported_dropped_document_ext(ext: &str) -> bool {
    matches!(
        ext.to_lowercase().as_str(),
        "md" | "markdown"
            | "mdown"
            | "mkd"
            | "mkdn"
            | "txt"
            | "csv"
            | "tsv"
            | "json"
            | "jsonc"
            | "yaml"
            | "yml"
            | "toml"
    )
}
