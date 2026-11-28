//! Input handling for the Ferrite application.
//!
//! This module contains pre-render input consumption: undo/redo key interception,
//! move-line key consumption, smart paste, and auto-close bracket handling.

use super::helpers::modifier_symbol;
use super::FerriteApp;
use crate::config::{ShortcutCommand, ViewMode};
use crate::state::Selection;
use crate::string_utils::{char_index_to_byte_index, rope_line_col_to_char_index};
use arboard::Clipboard;
use eframe::egui;
use log::{debug, warn};
use rust_i18n::t;

/// How the paste shortcut shows up in this frame's events.
///
/// egui_winit swallows the *press* of Ctrl/Cmd+V: it reads clipboard text and
/// emits `Event::Paste` only when text is available — never a `Key` event. An
/// image-only clipboard therefore produces nothing on press (QA ISS-5). The
/// *release* of V is still delivered as `Key { pressed: false }`, so that is the
/// only reliable native signal for a non-text paste.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct PasteSignals {
    /// `Event::Paste(text)` present (egui_winit found clipboard text).
    paste_event: bool,
    /// Ctrl/Cmd+V key-down (web / non-winit backends; never seen via egui_winit).
    key_press: bool,
    /// Ctrl/Cmd+V key-up (the native signal for image-only clipboards).
    key_release: bool,
}

impl PasteSignals {
    fn from_events(events: &[egui::Event]) -> Self {
        let mut s = Self::default();
        for e in events {
            match e {
                egui::Event::Paste(_) => s.paste_event = true,
                egui::Event::Key {
                    key: egui::Key::V,
                    pressed,
                    repeat: false,
                    modifiers,
                    ..
                } if modifiers.command && !modifiers.shift => {
                    if *pressed {
                        s.key_press = true;
                    } else {
                        s.key_release = true;
                    }
                }
                _ => {}
            }
        }
        s
    }

    fn any(self) -> bool {
        self.paste_event || self.key_press || self.key_release
    }
}

/// Remove `Event::Text` entries that are the typed-letter side effect of the
/// given shortcut keys (e.g. `Text("z")` accompanying `Key(Z, alt)`).
fn strip_text_events_for_keys(events: &mut Vec<egui::Event>, keys: &[egui::Key]) {
    events.retain(|e| match e {
        egui::Event::Text(text) => !keys.iter().any(|key| text.eq_ignore_ascii_case(key.name())),
        _ => true,
    });
}

/// True when this frame may need smart-paste handling (paste event or Ctrl/Cmd+V).
fn events_indicate_paste(events: &[egui::Event]) -> bool {
    PasteSignals::from_events(events).any()
}

/// True when this frame may need pre-render auto-close bracket handling.
fn events_indicate_auto_close(events: &[egui::Event], has_selection: bool) -> bool {
    events.iter().any(|e| {
        let egui::Event::Text(text) = e else {
            return false;
        };
        if text.chars().count() != 1 {
            return false;
        }
        let ch = text.chars().next().unwrap();
        if has_selection {
            FerriteApp::get_closing_bracket(ch).is_some()
        } else {
            FerriteApp::is_closing_bracket(ch)
        }
    })
}

/// Map a (line, character-column) caret to a byte offset in `content`.
fn cursor_byte_from_line_col(content: &str, cursor_line: usize, cursor_col: usize) -> usize {
    let char_idx = rope_line_col_to_char_index(content, cursor_line, cursor_col);
    char_index_to_byte_index(content, char_idx)
}

/// Replace a char-index selection with a markdown link; returns new cursor char position.
fn replace_selection_with_link(
    content: &mut String,
    start_char: usize,
    end_char: usize,
    url: &str,
) -> usize {
    let start_byte = char_index_to_byte_index(content, start_char);
    let end_byte = char_index_to_byte_index(content, end_char);
    let selected_text = content[start_byte..end_byte].to_string();
    let link = format!("[{}]({})", selected_text, url);
    let link_len = link.chars().count();
    content.replace_range(start_byte..end_byte, &link);
    start_char + link_len
}

impl FerriteApp {
    /// Consume undo/redo keyboard events BEFORE rendering.
    ///
    /// This MUST be called before render_ui() to prevent egui's TextEdit from
    /// processing Ctrl+Z/Y with its built-in undo functionality. TextEdit has
    /// internal undo that would conflict with our custom undo system.
    ///
    /// By consuming these keys before the TextEdit is rendered, we ensure only
    /// our undo system handles the events.
    pub(crate) fn consume_undo_redo_keys(&mut self, ctx: &egui::Context) {
        // Skip if terminal has focus - let terminal handle all keyboard input
        if self.terminal_panel_state.terminal_has_focus {
            return;
        }

        let consumed_action: Option<bool> = ctx.input_mut(|i| {
            // Cmd+Shift+Z (macOS) / Ctrl+Shift+Z (Win/Linux): Redo (check first since it's more specific)
            if i.consume_key(
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                egui::Key::Z,
            ) {
                debug!(
                    "Keyboard shortcut: {}+Shift+Z (Redo) - consumed before render",
                    modifier_symbol()
                );
                return Some(false); // false = redo
            }
            // Cmd+Z (macOS) / Ctrl+Z (Win/Linux): Undo
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z) {
                debug!(
                    "Keyboard shortcut: {}+Z (Undo) - consumed before render",
                    modifier_symbol()
                );
                return Some(true); // true = undo
            }
            // Cmd+Y (macOS) / Ctrl+Y (Win/Linux): Redo
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::Y) {
                debug!(
                    "Keyboard shortcut: {}+Y (Redo) - consumed before render",
                    modifier_symbol()
                );
                return Some(false); // false = redo
            }
            None
        });

        // If undo/redo was consumed, handle it
        if let Some(is_undo) = consumed_action {
            if is_undo {
                self.handle_undo();
            } else {
                self.handle_redo();
            }
        }
    }

    /// Filter out Event::Cut when nothing is selected to prevent egui bug.
    ///
    /// Consume the command palette shortcut (default Alt+Space) BEFORE render.
    ///
    /// On Windows, Alt+Space opens the system window menu. On some Linux WMs it
    /// opens the window actions menu. By consuming the key pre-render we prevent
    /// both the OS handler and egui TextEdit from seeing it.
    pub(crate) fn consume_command_palette_key(&mut self, ctx: &egui::Context) {
        if self.terminal_panel_state.terminal_has_focus {
            return;
        }

        let binding = self
            .state
            .settings
            .keyboard_shortcuts
            .get(crate::config::ShortcutCommand::CommandPalette);
        let egui_mods = binding.modifiers.to_egui();
        let egui_key = binding.key.to_egui();

        let consumed = ctx.input_mut(|i| i.consume_key(egui_mods, egui_key));
        if consumed {
            debug!("Command palette shortcut consumed before render");
            self.command_palette.toggle();
        }
    }

    /// Consume Alt+Arrow keys BEFORE render to prevent TextEdit from processing them.
    /// This must be called before the editor widget is rendered.
    /// Returns the direction to move (-1 for up, 1 for down) if a move was requested.
    pub(crate) fn consume_move_line_keys(&mut self, ctx: &egui::Context) -> Option<isize> {
        // Skip if terminal has focus - let terminal handle its own input
        if self.terminal_panel_state.terminal_has_focus {
            return None;
        }

        ctx.input_mut(|i| {
            // Alt+Up: Move line up
            if i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowUp) {
                debug!("Keyboard shortcut: Alt+Up (Move Line Up) - consumed before render");
                return Some(-1);
            }
            // Alt+Down: Move line down
            if i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowDown) {
                debug!("Keyboard shortcut: Alt+Down (Move Line Down) - consumed before render");
                return Some(1);
            }
            None
        })
    }

    /// Drop `Event::Text` side effects of Alt-only shortcuts BEFORE render.
    ///
    /// Ctrl/Cmd combinations never produce text (egui_winit filters them), but
    /// Alt+letter does on X11/Wayland: Alt+Z arrives as `Key(Z, alt)` **and**
    /// `Text("z")`. Shortcuts are dispatched after render, so without this the
    /// editor has already inserted the `z` by the time word wrap toggles
    /// (QA ISS-62). Only the letter of a binding that actually matches this
    /// frame is removed; AltGr input (Ctrl+Alt on Windows) never matches an
    /// Alt-only binding.
    pub(crate) fn strip_alt_shortcut_text_events(&self, ctx: &egui::Context) {
        if self.terminal_panel_state.terminal_has_focus
            || self.settings_panel.is_capturing_keyboard_shortcut()
        {
            return;
        }
        let shortcuts = &self.state.settings.keyboard_shortcuts;
        ctx.input_mut(|i| {
            if !i.modifiers.alt || i.modifiers.command || i.modifiers.ctrl {
                return;
            }
            let matched_keys: Vec<egui::Key> = ShortcutCommand::all()
                .iter()
                .map(|cmd| shortcuts.get(*cmd))
                .filter(|binding| {
                    binding.modifiers.alt
                        && !binding.modifiers.ctrl
                        && !binding.modifiers.raw_ctrl
                        && binding.matches(i)
                })
                .map(|binding| binding.key.to_egui())
                .collect();
            if !matched_keys.is_empty() {
                strip_text_events_for_keys(&mut i.events, &matched_keys);
            }
        });
    }

    // ΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇ
    // Smart Paste for Links and Images
    // ΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇ

    /// Check if a string looks like a URL.
    ///
    /// Returns true for strings starting with common URL schemes:
    /// - `http://` or `https://`
    /// - Other schemes like `ftp://`, `file://`, etc.
    pub(crate) fn is_url(s: &str) -> bool {
        let s = s.trim();
        if s.is_empty() {
            return false;
        }

        // Check for common URL schemes
        if s.starts_with("http://") || s.starts_with("https://") {
            return true;
        }

        // Check for other valid URL schemes (alphanumeric + some chars, followed by ://)
        // Examples: ftp://, file://, mailto:, data:
        if let Some(colon_pos) = s.find(':') {
            let scheme = &s[..colon_pos];
            // Scheme must be alphanumeric or contain +, -, .
            // and must be followed by //
            if !scheme.is_empty()
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.')
                && scheme
                    .chars()
                    .next()
                    .map(|c| c.is_ascii_alphabetic())
                    .unwrap_or(false)
            {
                // Check for :// pattern. Use `str::get` (not direct slicing) because the
                // bytes after `colon_pos` can be the start of a multi-byte UTF-8 codepoint
                // when the user pastes mixed-script text such as `Hebrew: שלום עולם`.
                // Direct byte-slicing would panic on non-char-boundary indices and abort
                // the process in release builds (`panic = "abort"`).
                if s.get(colon_pos..colon_pos + 3) == Some("://") {
                    return true;
                }
            }
        }

        false
    }

    /// Check if a URL points to an image based on file extension.
    ///
    /// Checks for common image extensions: .png, .jpg, .jpeg, .gif, .webp, .svg, .bmp
    /// The check is case-insensitive and handles URLs with query strings.
    pub(crate) fn is_image_url(s: &str) -> bool {
        if !Self::is_url(s) {
            return false;
        }

        let s = s.trim();

        // Remove query string and fragment for extension check
        let path = s.split('?').next().unwrap_or(s);
        let path = path.split('#').next().unwrap_or(path);

        // Get the extension (case-insensitive)
        let path_lower = path.to_lowercase();

        path_lower.ends_with(".png")
            || path_lower.ends_with(".jpg")
            || path_lower.ends_with(".jpeg")
            || path_lower.ends_with(".gif")
            || path_lower.ends_with(".webp")
            || path_lower.ends_with(".svg")
            || path_lower.ends_with(".bmp")
            || path_lower.ends_with(".ico")
            || path_lower.ends_with(".tiff")
            || path_lower.ends_with(".tif")
    }

    /// Consume paste events BEFORE render to implement smart paste behavior.
    ///
    /// Smart paste transforms paste behavior based on context:
    /// - Pasting a URL with text selected: Creates markdown link `[selected](url)`
    /// - Pasting an image URL with no selection: Creates markdown image `![](url)`
    /// - Pasting OS clipboard image bytes: Saves under `./assets/` and inserts `![](assets/…)`
    /// - Otherwise: Normal paste behavior
    ///
    /// Uses FerriteEditor's selection state (which is authoritative) rather than
    /// tab.cursors which may be stale.
    ///
    /// Returns true if a paste event was consumed and handled with smart behavior.
    pub(crate) fn consume_smart_paste(&mut self, ctx: &egui::Context) -> bool {
        use crate::editor::get_ferrite_editor_mut;

        if self.terminal_panel_state.terminal_has_focus
            && self.terminal_panel_state.renaming_index.is_none()
        {
            return false;
        }

        let Some(tab) = self.state.active_tab() else {
            return false;
        };
        let tab_id = tab.id;

        if !ctx.input(|input| events_indicate_paste(&input.events)) {
            return false;
        }

        // Case 0: OS clipboard image pixels → `./assets/` + markdown.
        // Prefer this before URL smart-paste: browser "Copy image" often provides
        // both RGBA bytes and an https URL; local-first policy wins.
        if self.try_consume_clipboard_image_paste(ctx) {
            return true;
        }

        // Query FerriteEditor for authoritative selection state
        // This is the actual selection visible in the editor, not the potentially stale tab.cursors
        let editor_state: Option<(bool, String, usize, usize, Option<(usize, usize)>)> =
            get_ferrite_editor_mut(ctx, tab_id, |editor| {
                let has_sel = editor.has_selection();
                let selected_text = if has_sel {
                    editor.selected_text()
                } else {
                    String::new()
                };
                let cursor = editor.cursor();
                let selection_chars = if has_sel {
                    let sel = editor.primary_selection();
                    let (start, end) = sel.ordered();
                    Some((
                        editor.cursor_to_char_pos(start),
                        editor.cursor_to_char_pos(end),
                    ))
                } else {
                    None
                };
                (
                    has_sel,
                    selected_text,
                    cursor.line,
                    cursor.column,
                    selection_chars,
                )
            });

        let (
            has_selection,
            selected_text_from_editor,
            cursor_line,
            cursor_col,
            selection_char_range,
        ) = match editor_state {
            Some(state) => state,
            None => {
                // No FerriteEditor available - fall back to tab state
                let tab = self.state.active_tab().unwrap();
                (
                    false,
                    String::new(),
                    tab.cursor_position.0,
                    tab.cursor_position.1,
                    None,
                )
            }
        };

        // Scan for paste events
        #[derive(Debug)]
        enum SmartPasteAction {
            /// Create markdown link: [selected_text](url)
            CreateLink { url: String, selected_text: String },
            /// Create markdown image: ![](url)
            CreateImage { url: String },
        }

        let selected_text_clone = selected_text_from_editor.clone();
        let action: Option<(usize, SmartPasteAction)> = ctx.input(|input| {
            for (idx, event) in input.events.iter().enumerate() {
                if let egui::Event::Paste(pasted_text) = event {
                    let trimmed = pasted_text.trim();

                    // Case 1: URL pasted with text selected -> create markdown link
                    if has_selection && !selected_text_clone.is_empty() && Self::is_url(trimmed) {
                        return Some((
                            idx,
                            SmartPasteAction::CreateLink {
                                url: trimmed.to_string(),
                                selected_text: selected_text_clone.clone(),
                            },
                        ));
                    }

                    // Case 2: Image URL pasted with no selection -> create markdown image
                    // (markdown link only — does not fetch remote image bytes)
                    if !has_selection && Self::is_image_url(trimmed) {
                        return Some((
                            idx,
                            SmartPasteAction::CreateImage {
                                url: trimmed.to_string(),
                            },
                        ));
                    }

                    // Case 3: Regular URL with no selection -> let normal paste handle it
                    // Case 4: Non-URL paste -> let normal paste handle it
                }
            }
            None
        });

        // If we found an action, consume the event and apply it
        if let Some((event_idx, action)) = action {
            // Remove the paste event to prevent FerriteEditor from handling it
            ctx.input_mut(|input| {
                if event_idx < input.events.len() {
                    input.events.remove(event_idx);
                }
            });

            // Get mutable access to tab
            let tab = self.state.active_tab_mut().unwrap();
            let old_content = tab.materialize_text();
            let old_cursor = tab.cursors.primary().head;

            match action {
                SmartPasteAction::CreateLink { url, selected_text } => {
                    let Some((start_char, end_char)) = selection_char_range else {
                        warn!(
                            "Smart paste: No selection char range for link paste of '{}'",
                            selected_text
                        );
                        return true;
                    };

                    let mut mismatch = false;
                    let new_cursor_pos = tab.edit_text(|text| {
                        let start_byte = char_index_to_byte_index(text, start_char);
                        let end_byte = char_index_to_byte_index(text, end_char);
                        if text.get(start_byte..end_byte) != Some(selected_text.as_str()) {
                            mismatch = true;
                            return 0;
                        }
                        replace_selection_with_link(text, start_char, end_char, &url)
                    });
                    if mismatch {
                        warn!(
                            "Smart paste: Selection text mismatch for '{}'",
                            selected_text
                        );
                        return true;
                    }

                    tab.pending_cursor_restore = Some(new_cursor_pos);
                    tab.cursors
                        .set_single(crate::state::Selection::cursor(new_cursor_pos));
                    tab.sync_cursor_from_primary();

                    tab.record_edit(old_content, old_cursor);

                    debug!(
                        "Smart paste: Created link [{}]({}) at char {}..{}",
                        selected_text, url, start_char, end_char
                    );
                }
                SmartPasteAction::CreateImage { url } => {
                    // Build markdown image: ![](url)
                    let image = format!("![]({})", url);
                    let image_len = image.chars().count();

                    let cursor_char_pos = tab.edit_text(|text| {
                        let cursor_byte_pos =
                            cursor_byte_from_line_col(text, cursor_line, cursor_col);
                        text.insert_str(cursor_byte_pos, &image);
                        text[..cursor_byte_pos].chars().count()
                    });
                    let new_cursor_pos = cursor_char_pos + image_len;
                    tab.pending_cursor_restore = Some(new_cursor_pos);
                    tab.cursors
                        .set_single(crate::state::Selection::cursor(new_cursor_pos));
                    tab.sync_cursor_from_primary();

                    // Record for undo
                    tab.record_edit(old_content, old_cursor);

                    debug!(
                        "Smart paste: Created image ![](url) with url='{}' at line {} col {}",
                        url, cursor_line, cursor_col
                    );
                }
            }

            return true;
        }

        false
    }

    /// When Ctrl/Cmd+V is pressed with image pixels on the clipboard, save under
    /// `./assets/` and insert markdown. Prefer raw / split as targets; skip when
    /// Rendered + preview lock would block preview-targeted mutation.
    ///
    /// Plain prose `Event::Paste` still wins over image bytes. URL paste text does
    /// **not** block image bytes (browser "Copy image" dual format).
    fn try_consume_clipboard_image_paste(&mut self, ctx: &egui::Context) -> bool {
        let Some(tab) = self.state.active_tab() else {
            return false;
        };

        if tab.is_special() || tab.is_image_viewer() || tab.is_pdf_viewer() {
            return false;
        }

        // Preview lock: do not mutate when paste would target locked rendered preview.
        // Raw and Split still accept paste into the source buffer.
        if tab.view_mode == ViewMode::Rendered && tab.is_preview_locked() {
            return false;
        }

        // Image-only clipboards produce no Event::Paste and (through egui_winit)
        // no Key press either — only the V key *release* reaches us. Accept any
        // of the three signals; Shift (Ctrl+Shift+V) and auto-repeat are excluded
        // so holding the shortcut cannot spam asset files.
        let signals = ctx.input(|input| PasteSignals::from_events(&input.events));
        if !signals.any() {
            return false;
        }

        // Focus guard: when another widget owns keyboard focus (Find bar,
        // settings field, an active rendered-block TextEdit, a rename box…)
        // Ctrl+V belongs to that widget — pasting an image into the document
        // from there is never the user's intent. Allowed: no focus at all
        // (e.g. rendered preview) or the raw FerriteEditor itself.
        let tab_id = tab.id;
        if let Some(focused_id) = ctx.memory(|m| m.focused()) {
            let editor_owns_focus = crate::editor::get_ferrite_editor_mut(ctx, tab_id, |editor| {
                editor.last_widget_id == Some(focused_id)
            })
            .unwrap_or(false);
            if !editor_owns_focus {
                // Diagnostic for QA ISS-66 (X11 Ctrl+V image paste inserted nothing
                // with no toast): make every silent exit of this path visible.
                debug!(
                    "Image paste: skipped, focus {:?} is not the raw editor ({:?})",
                    focused_id, signals
                );
                return false;
            }
        }

        // Prefer non-URL text paste (prose / code) over image bytes when both exist.
        let paste_text = ctx.input(|input| {
            input.events.iter().find_map(|e| match e {
                egui::Event::Paste(text) => {
                    let trimmed = text.trim();
                    if trimmed.is_empty() {
                        None
                    } else {
                        Some(trimmed.to_string())
                    }
                }
                _ => None,
            })
        });
        if let Some(ref text) = paste_text {
            if !Self::is_url(text) {
                return false;
            }
        }

        // Release-only frame: the press already delivered any text payload as
        // `Event::Paste` (handled last frame as prose or URL). If the clipboard
        // still holds text, this release must not paste a second time.
        if signals.key_release && !signals.key_press && !signals.paste_event {
            let has_text = Clipboard::new()
                .and_then(|mut cb| cb.get_text())
                .map(|t| !t.trim().is_empty())
                .unwrap_or(false);
            if has_text {
                debug!("Image paste: release-only frame but clipboard holds text; skipped");
                return false;
            }
        }

        if !self.paste_clipboard_image_at_caret(ctx) {
            debug!("Image paste: nothing pasted ({:?})", signals);
            return false;
        }

        // Consume the paste shortcut / stray Paste events so the editor does not
        // also paste — including when the image was declined or failed, so we do
        // not fall through to a text paste of the same clipboard.
        ctx.input_mut(|input| {
            let _ = input.consume_key(egui::Modifiers::COMMAND, egui::Key::V);
            input.events.retain(|e| !matches!(e, egui::Event::Paste(_)));
        });
        true
    }

    /// Read image pixels from the OS clipboard and paste them into the active
    /// tab at the raw editor caret. Shared by Ctrl/Cmd+V and the raw editor
    /// context menu (which defers here when the tab has no `assets/` yet).
    ///
    /// Returns `true` when the clipboard image was handled — inserted, declined
    /// at the Save As prompt, or failed to save (toast / error already shown).
    /// Returns `false` when there was no readable image, so the caller can let a
    /// text payload paste normally.
    pub(crate) fn paste_clipboard_image_at_caret(&mut self, ctx: &egui::Context) -> bool {
        let Some(tab_id) = self.state.active_tab().map(|t| t.id) else {
            return false;
        };

        // Sync FerriteEditor cursor into tab so insert lands at the visible caret.
        if let Some((line, col)) = crate::editor::get_ferrite_editor_mut(ctx, tab_id, |editor| {
            let c = editor.cursor();
            (c.line, c.column)
        }) {
            if let Some(tab) = self.state.active_tab_mut() {
                tab.cursor_position = (line, col);
            }
        }

        let image = match Clipboard::new().and_then(|mut cb| cb.get_image()) {
            Ok(img) => img,
            // No image on the clipboard is the normal Ctrl+V case — stay silent
            // (no toast) and let the editor handle the (text) paste.
            Err(arboard::Error::ContentNotAvailable) => {
                debug!("Image paste: clipboard has no image");
                return false;
            }
            // The clipboard *claims* an image but reading it failed (e.g. X11
            // "incorrect type received from clipboard"). Tell the user instead of
            // silently doing nothing (QA ISS-46); report it as unhandled so a
            // text payload, if any, still pastes.
            Err(e) => {
                warn!("Clipboard image read failed: {}", e);
                let time = self.get_app_time();
                self.state.show_toast(
                    t!("image_paste.clipboard_read_failed", error = e.to_string()).to_string(),
                    time,
                    4.0,
                );
                return false;
            }
        };

        match self.handle_clipboard_image_paste(
            ctx,
            image.width,
            image.height,
            image.bytes.as_ref(),
        ) {
            // Untitled tab and the Save As prompt was declined (toast shown).
            Ok(None) => {}
            Ok(Some(_)) => {
                let time = self.get_app_time();
                self.state
                    .show_toast(t!("notification.image_added").to_string(), time, 2.5);
                debug!("Smart paste: Saved clipboard image under assets/");
            }
            Err(e) => {
                warn!("Failed to paste clipboard image: {}", e);
                self.state
                    .show_error(t!("error.image_failed", error = e).to_string());
            }
        }
        true
    }

    // ΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇ
    // Auto-close Brackets & Quotes
    // ΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇΓöÇ

    /// Get the closing character for an opener, if it's a valid opener.
    pub(crate) fn get_closing_bracket(opener: char) -> Option<char> {
        match opener {
            '(' => Some(')'),
            '[' => Some(']'),
            '{' => Some('}'),
            '"' => Some('"'),
            '\'' => Some('\''),
            '`' => Some('`'),
            _ => None,
        }
    }

    /// Check if a character is a closing bracket/quote.
    pub(crate) fn is_closing_bracket(ch: char) -> bool {
        matches!(ch, ')' | ']' | '}' | '"' | '\'' | '`')
    }

    /// Whether an opener already in the buffer should receive an inserted closer.
    ///
    /// `cursor_after_opener` is the char index immediately after that opener.
    /// Refuses type-through (the next char is already the closer), a same-character
    /// run (backtick fences and `"` / `'` runs), an odd quote count on the line
    /// (this character closes an existing span), and quotes typed after an
    /// alphanumeric (contractions).
    pub(crate) fn should_insert_auto_closer(
        content: &str,
        cursor_after_opener: usize,
        opener: char,
    ) -> bool {
        let Some(closer) = Self::get_closing_bracket(opener) else {
            return false;
        };
        if cursor_after_opener == 0 {
            return false;
        }

        let mut prev_on_line: Option<char> = None;
        let mut same_before_on_line = 0usize;
        let mut at = 0usize;
        let mut chars = content.chars();
        let mut opener_char = None;
        while let Some(ch) = chars.next() {
            if at == cursor_after_opener - 1 {
                opener_char = Some(ch);
                break;
            }
            if ch == '\n' || ch == '\r' {
                prev_on_line = None;
                same_before_on_line = 0;
            } else {
                if ch == opener {
                    same_before_on_line += 1;
                }
                prev_on_line = Some(ch);
            }
            at += 1;
        }
        if opener_char != Some(opener) {
            return false;
        }
        // Type-through: closer is already the next character.
        if chars.next() == Some(closer) {
            return false;
        }
        if matches!(opener, '"' | '\'' | '`') {
            if prev_on_line.is_some_and(|c| c.is_alphanumeric() || c == opener) {
                return false;
            }
            // Odd count before this opener means it closes an open span.
            if same_before_on_line % 2 == 1 {
                return false;
            }
        }
        true
    }

    /// Handle auto-close brackets BEFORE render.
    ///
    /// This handles two cases that require consuming input events before TextEdit:
    /// 1. Skip-over: When typing a closer and the next character is the same closer,
    ///    move cursor forward instead of inserting a duplicate.
    /// 2. Selection wrapping: When typing an opener with text selected,
    ///    wrap the selection with the bracket pair.
    ///
    /// Returns true if an event was consumed and handled.
    pub(crate) fn handle_auto_close_pre_render(&mut self, ctx: &egui::Context) -> bool {
        // Skip if terminal has focus - let terminal handle its own input
        if self.terminal_panel_state.terminal_has_focus {
            return false;
        }

        if !self.state.settings.auto_close_brackets {
            return false;
        }

        let Some(tab) = self.state.active_tab_mut() else {
            return false;
        };

        // Get cursor info upfront to avoid borrow issues
        let primary = tab.cursors.primary();
        let cursor_char_pos = primary.head;
        let has_selection = primary.is_selection();
        let selection_range = if has_selection {
            Some(primary.range())
        } else {
            None
        };

        if !ctx.input(|input| events_indicate_auto_close(&input.events, has_selection)) {
            return false;
        }

        // Get content for skip-over peek (only when a bracket key is present this frame)
        let content = tab.materialize_text();

        // Helper to convert char position to byte position
        let char_to_byte = |text: &str, char_idx: usize| -> usize {
            text.char_indices()
                .nth(char_idx)
                .map(|(byte_idx, _)| byte_idx)
                .unwrap_or(text.len())
        };

        // First, check input events to determine what action to take (if any)
        #[derive(Debug)]
        enum AutoCloseAction {
            WrapSelection { opener: char, closer: char },
            SkipOver { closer: char },
        }

        let action: Option<(usize, AutoCloseAction)> = ctx.input(|input| {
            for (idx, event) in input.events.iter().enumerate() {
                if let egui::Event::Text(text) = event {
                    // Only handle single-character input
                    if text.chars().count() != 1 {
                        continue;
                    }

                    let ch = text.chars().next().unwrap();

                    // Case 1: Selection wrapping with opener
                    if has_selection {
                        if let Some(closer) = Self::get_closing_bracket(ch) {
                            return Some((
                                idx,
                                AutoCloseAction::WrapSelection { opener: ch, closer },
                            ));
                        }
                    }

                    // Case 2: Type-through — closer already sits after the caret.
                    if !has_selection && Self::is_closing_bracket(ch) {
                        let cursor_byte = char_to_byte(&content, cursor_char_pos);
                        let next_char = content[cursor_byte..].chars().next();

                        if next_char == Some(ch) {
                            return Some((idx, AutoCloseAction::SkipOver { closer: ch }));
                        }
                    }

                    // Opener with no selection: fence / quote-run / type-through
                    // stays a normal insert (post-render must not add a closer).
                    if !has_selection && Self::get_closing_bracket(ch).is_some() {
                        let cursor_byte = char_to_byte(&content, cursor_char_pos);
                        let mut hypothetical = String::with_capacity(content.len() + 4);
                        hypothetical.push_str(&content[..cursor_byte]);
                        hypothetical.push(ch);
                        hypothetical.push_str(&content[cursor_byte..]);
                        if !Self::should_insert_auto_closer(&hypothetical, cursor_char_pos + 1, ch)
                        {
                            continue;
                        }
                    }
                }
            }
            None
        });

        // If we found an action, consume the event and apply it
        if let Some((event_idx, action)) = action {
            // Remove the event first
            ctx.input_mut(|input| {
                input.events.remove(event_idx);
            });

            // Get mutable tab reference again
            let tab = self.state.active_tab_mut().unwrap();

            match action {
                AutoCloseAction::WrapSelection { opener, closer } => {
                    let (start_char, end_char) = selection_range.unwrap();
                    let old_content = tab.materialize_text();
                    let old_cursor = cursor_char_pos;
                    let (selected_text, selected_len) = tab.edit_text(|text| {
                        let start_byte = char_to_byte(text, start_char);
                        let end_byte = char_to_byte(text, end_char);
                        let selected_text = text[start_byte..end_byte].to_string();
                        let selected_len = selected_text.chars().count();
                        let wrapped = format!("{opener}{selected_text}{closer}");
                        text.replace_range(start_byte..end_byte, &wrapped);
                        (selected_text, selected_len)
                    });

                    // Position cursor after the closing bracket
                    let new_cursor_pos = start_char + 1 + selected_len + 1;
                    tab.pending_cursor_restore = Some(new_cursor_pos);
                    tab.cursors.set_single(Selection::cursor(new_cursor_pos));
                    tab.sync_cursor_from_primary();

                    // Record for undo
                    tab.record_edit(old_content, old_cursor);

                    debug!(
                        "Auto-close: Wrapped selection '{}' with {}...{}",
                        selected_text, opener, closer
                    );
                }
                AutoCloseAction::SkipOver { closer } => {
                    // Just move cursor forward, don't insert
                    let new_cursor_pos = cursor_char_pos + 1;
                    tab.pending_cursor_restore = Some(new_cursor_pos);
                    tab.cursors.set_single(Selection::cursor(new_cursor_pos));
                    tab.sync_cursor_from_primary();

                    debug!("Auto-close: Skip-over for '{}'", closer);
                }
            }

            return true;
        }

        false
    }

    /// Handle auto-close brackets AFTER render.
    ///
    /// This handles auto-pair insertion: When an opener was just typed (no selection),
    /// insert the closing bracket immediately after and position cursor between them.
    ///
    /// This runs after TextEdit has processed input, so we detect what was just typed
    /// by comparing the current state with the pre-render snapshot.
    pub(crate) fn handle_auto_close_post_render(
        &mut self,
        pre_render_content: &str,
        _pre_render_cursor: usize,
    ) {
        if !self.state.settings.auto_close_brackets {
            return;
        }

        let Some(tab) = self.state.active_tab_mut() else {
            return;
        };

        // Check if exactly one character was inserted at the cursor position
        let content_len_diff =
            tab.document().len() as isize - pre_render_content.chars().count() as isize;

        if content_len_diff != 1 {
            return; // Not a single character insertion
        }

        // Get current cursor position (should be after the just-typed character)
        let cursor_char_pos = tab.cursors.primary().head;

        // The just-typed character is at cursor_pos - 1
        if cursor_char_pos == 0 {
            return;
        }

        // Helper to convert char position to byte position
        let char_to_byte = |text: &str, char_idx: usize| -> usize {
            text.char_indices()
                .nth(char_idx)
                .map(|(byte_idx, _)| byte_idx)
                .unwrap_or(text.len())
        };

        let just_typed = tab.with_text(|text| {
            let prev_char_byte = char_to_byte(text, cursor_char_pos - 1);
            let cursor_byte = char_to_byte(text, cursor_char_pos);
            text[prev_char_byte..cursor_byte].chars().next()
        });

        if let Some(opener) = just_typed {
            if let Some(closer) = Self::get_closing_bracket(opener) {
                if !tab.with_text(|text| {
                    Self::should_insert_auto_closer(text, cursor_char_pos, opener)
                }) {
                    return;
                }
                let cursor_byte = tab.with_text(|text| char_to_byte(text, cursor_char_pos));
                tab.edit_text(|text| {
                    text.insert(cursor_byte, closer);
                });

                // Keep cursor between the brackets (position hasn't changed)
                // TextEdit will update, but we want cursor to stay where it is
                tab.pending_cursor_restore = Some(cursor_char_pos);

                debug!("Auto-close: Inserted '{}' after '{}'", closer, opener);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_url_recognises_common_schemes() {
        assert!(FerriteApp::is_url("http://example.com"));
        assert!(FerriteApp::is_url("https://example.com/path?q=1#frag"));
        assert!(FerriteApp::is_url("ftp://files.example.com"));
        assert!(FerriteApp::is_url("file:///home/user/x.md"));
        assert!(FerriteApp::is_url("  https://example.com  ")); // trims
    }

    #[test]
    fn is_url_rejects_non_urls() {
        assert!(!FerriteApp::is_url(""));
        assert!(!FerriteApp::is_url("just plain text"));
        assert!(!FerriteApp::is_url("mailto:user@example.com")); // no `://`
        assert!(!FerriteApp::is_url("foo:bar")); // no `://`
        assert!(!FerriteApp::is_url("123://example.com")); // scheme must start alpha
    }

    /// Regression test for the v0.3.0 paste-crash:
    /// `is_url` on text whose first colon is followed by a multi-byte UTF-8
    /// codepoint (e.g. `Hebrew: שלום עולם`) used to panic with
    /// "byte index N is not a char boundary", aborting the process in a
    /// `panic = "abort"` release build (STATUS_STACK_BUFFER_OVERRUN).
    /// See `docs/technical/platform/v0.3.0-regression-matrix.md` Issue I-3.
    #[test]
    fn is_url_does_not_panic_on_mixed_script_text() {
        // Each of these previously panicked at `&s[colon_pos..colon_pos + 3]`
        // because the byte right after `:` was the start of a 2-/3-/4-byte UTF-8
        // codepoint, so `colon_pos + 3` landed mid-codepoint.
        assert!(!FerriteApp::is_url("Hebrew: שלום עולם")); // 2-byte char after `:`
        assert!(!FerriteApp::is_url("Bengali: আমি বাংলা")); // 3-byte char after `:`
        assert!(!FerriteApp::is_url("Hindi: नमस्ते दुनिया")); // 3-byte char after `:`
        assert!(!FerriteApp::is_url("Arabic: مرحبا بالعالم")); // 2-byte char after `:`
        assert!(!FerriteApp::is_url("note: 你好")); // 3-byte CJK after `:`
        assert!(!FerriteApp::is_url("emoji: 👨‍👩‍👧")); // 4-byte emoji after `:`
                                                   // Edge: single colon with nothing after
        assert!(!FerriteApp::is_url("a:"));
        // Edge: short scheme-like prefix that ends mid-multi-byte char
        assert!(!FerriteApp::is_url("a:ש"));
    }

    #[test]
    fn is_image_url_does_not_panic_on_mixed_script_text() {
        // is_image_url calls is_url first; the panic was reached via this path
        // (frame 21 in the v0.3.0-rc backtrace).
        assert!(!FerriteApp::is_image_url("Hebrew: שלום עולם"));
        assert!(!FerriteApp::is_image_url("emoji line 👨‍👩‍👧 here"));
    }

    #[test]
    fn is_image_url_recognises_image_extensions() {
        assert!(FerriteApp::is_image_url("https://example.com/photo.png"));
        assert!(FerriteApp::is_image_url("https://example.com/photo.JPG")); // case-insensitive
        assert!(FerriteApp::is_image_url("https://example.com/x.gif?v=2"));
        assert!(FerriteApp::is_image_url("https://example.com/x.webp#frag"));
        assert!(!FerriteApp::is_image_url("https://example.com/page.html"));
        assert!(!FerriteApp::is_image_url("not a url at all.png"));
    }

    #[test]
    fn replace_selection_with_link_multibyte_cjk_context() {
        let mut content = "日本語日本語日本語日本語 hello world".to_string();
        // 4×3 CJK chars + space = 13; "hello" occupies chars 13..18
        let new_cursor = replace_selection_with_link(&mut content, 13, 18, "https://x.y");
        assert_eq!(
            content,
            "日本語日本語日本語日本語 [hello](https://x.y) world"
        );
        assert_eq!(new_cursor, 13 + "[hello](https://x.y)".chars().count());
    }

    #[test]
    fn replace_selection_with_link_after_emoji() {
        let prefix = "👨‍👩‍👧 ";
        let mut content = format!("{}hello", prefix);
        let hello_start = prefix.chars().count();
        let hello_end = hello_start + "hello".chars().count();
        let new_cursor =
            replace_selection_with_link(&mut content, hello_start, hello_end, "https://x.y");
        assert_eq!(content, format!("{}[hello](https://x.y)", prefix));
        assert_eq!(
            new_cursor,
            hello_start + "[hello](https://x.y)".chars().count()
        );
    }

    #[test]
    fn replace_selection_with_link_ascii_regression() {
        let mut content = "see hello there".to_string();
        let new_cursor = replace_selection_with_link(&mut content, 4, 9, "https://example.com");
        assert_eq!(content, "see [hello](https://example.com) there");
        assert_eq!(
            new_cursor,
            4 + "[hello](https://example.com)".chars().count()
        );
    }

    #[test]
    fn events_indicate_paste_only_on_paste_or_ctrl_v() {
        use eframe::egui::{Event, Key, Modifiers};

        assert!(!events_indicate_paste(&[]));
        assert!(!events_indicate_paste(&[Event::Copy]));
        assert!(events_indicate_paste(&[Event::Paste("https://x.y".into())]));
        assert!(events_indicate_paste(&[Event::Key {
            key: Key::V,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }]));
        assert!(!events_indicate_paste(&[Event::Key {
            key: Key::V,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND | Modifiers::SHIFT,
        }]));
    }

    #[test]
    fn strip_text_events_for_keys_drops_only_the_shortcut_letter() {
        // QA ISS-62: Alt+Z on X11 arrives as Key(Z, alt) + Text("z").
        use eframe::egui::{Event, Key, Modifiers};

        let key_event = Event::Key {
            key: Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::ALT,
        };
        let mut events = vec![
            key_event.clone(),
            Event::Text("z".into()),
            Event::Text("Z".into()),
            Event::Text("a".into()),
            Event::Text("zz".into()),
        ];
        strip_text_events_for_keys(&mut events, &[Key::Z]);
        assert_eq!(
            events,
            vec![key_event, Event::Text("a".into()), Event::Text("zz".into()),]
        );
    }

    #[test]
    fn paste_signals_distinguish_press_release_and_paste_event() {
        // QA ISS-5: egui_winit swallows the Ctrl+V press for image-only
        // clipboards; the release is the only key event we ever see.
        use eframe::egui::{Event, Key, Modifiers};

        let release = Event::Key {
            key: Key::V,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        };
        let s = PasteSignals::from_events(std::slice::from_ref(&release));
        assert!(s.key_release && !s.key_press && !s.paste_event);
        assert!(events_indicate_paste(&[release]));

        // Release without Ctrl held (Ctrl let go first) is not a paste.
        assert!(!events_indicate_paste(&[Event::Key {
            key: Key::V,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]));

        // Ctrl+Shift+V release is some other binding.
        assert!(!events_indicate_paste(&[Event::Key {
            key: Key::V,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: Modifiers::COMMAND | Modifiers::SHIFT,
        }]));

        let s = PasteSignals::from_events(&[Event::Paste("x".into())]);
        assert!(s.paste_event && !s.key_press && !s.key_release);
    }

    #[test]
    fn events_indicate_auto_close_only_on_bracket_keys() {
        use eframe::egui::Event;

        assert!(!events_indicate_auto_close(&[], false));
        assert!(!events_indicate_auto_close(
            &[Event::Text("a".into())],
            false
        ));
        assert!(events_indicate_auto_close(
            &[Event::Text(")".into())],
            false
        ));
        assert!(events_indicate_auto_close(&[Event::Text("(".into())], true));
        assert!(!events_indicate_auto_close(
            &[Event::Text("(".into())],
            false
        ));
    }

    #[test]
    fn auto_closer_inserts_once_for_a_fresh_opener() {
        assert!(FerriteApp::should_insert_auto_closer("(", 1, '('));
        assert!(FerriteApp::should_insert_auto_closer("`", 1, '`'));
        assert!(FerriteApp::should_insert_auto_closer("\"", 1, '"'));
        assert!(FerriteApp::should_insert_auto_closer("'", 1, '\''));
    }

    #[test]
    fn auto_closer_type_through_when_closer_already_follows() {
        assert!(!FerriteApp::should_insert_auto_closer("()", 1, '('));
        assert!(!FerriteApp::should_insert_auto_closer("[]", 1, '['));
        assert!(!FerriteApp::should_insert_auto_closer("{}", 1, '{'));
        assert!(!FerriteApp::should_insert_auto_closer("``", 1, '`'));
        assert!(!FerriteApp::should_insert_auto_closer("\"\"", 1, '"'));
    }

    #[test]
    fn auto_closer_skips_backtick_fence_and_quote_runs() {
        // Previous char is the same opener: building ``` or """.
        assert!(!FerriteApp::should_insert_auto_closer("``", 2, '`'));
        assert!(!FerriteApp::should_insert_auto_closer("```", 3, '`'));
        assert!(!FerriteApp::should_insert_auto_closer("\"\"", 2, '"'));
        assert!(!FerriteApp::should_insert_auto_closer("''", 2, '\''));
        // Odd count on the line closes an existing span (`code` / "hello").
        assert!(!FerriteApp::should_insert_auto_closer("`code`", 6, '`'));
        assert!(!FerriteApp::should_insert_auto_closer("\"hello\"", 6, '"'));
        // Even count starts a new span.
        assert!(FerriteApp::should_insert_auto_closer("`code` `", 8, '`'));
        assert!(FerriteApp::should_insert_auto_closer(
            "\"hello\" \"",
            9,
            '"'
        ));
    }

    #[test]
    fn auto_closer_skips_quote_after_alphanumeric() {
        assert!(!FerriteApp::should_insert_auto_closer("can'", 4, '\''));
        assert!(!FerriteApp::should_insert_auto_closer("a`", 2, '`'));
        assert!(FerriteApp::should_insert_auto_closer("can '", 5, '\''));
    }

    #[test]
    fn typing_mermaid_fence_inserts_at_most_one_closer() {
        // Caret stays between an auto-pair. The second backtick type-throughs;
        // further backticks extend the fence and do not pair again.
        let mut content = String::new();
        let mut cursor = 0usize;
        let mut inserts = 0usize;
        for ch in "```mermaid".chars() {
            if content.chars().nth(cursor) == Some(ch) && FerriteApp::is_closing_bracket(ch) {
                cursor += 1;
                continue;
            }
            let byte: usize = content.chars().take(cursor).map(|c| c.len_utf8()).sum();
            content.insert(byte, ch);
            cursor += 1;
            if let Some(closer) = FerriteApp::get_closing_bracket(ch) {
                if FerriteApp::should_insert_auto_closer(&content, cursor, ch) {
                    let at: usize = content.chars().take(cursor).map(|c| c.len_utf8()).sum();
                    content.insert(at, closer);
                    inserts += 1;
                }
            }
        }
        assert_eq!(inserts, 1, "one Auto-close insert for the opening backtick");
        assert_eq!(content, "```mermaid");
    }

    /// Split / rendered path: full-buffer skip-over and post-render closer insert.
    fn simulate_split_auto_close(input: &str) -> (String, usize) {
        let mut content = String::new();
        let mut cursor = 0usize;
        for ch in input.chars() {
            if !FerriteApp::is_closing_bracket(ch) && FerriteApp::get_closing_bracket(ch).is_none()
            {
                let byte: usize = content.chars().take(cursor).map(|c| c.len_utf8()).sum();
                content.insert(byte, ch);
                cursor += 1;
                continue;
            }
            let next = content.chars().nth(cursor);
            if next == Some(ch) && FerriteApp::is_closing_bracket(ch) {
                cursor += 1;
                continue;
            }
            let byte: usize = content.chars().take(cursor).map(|c| c.len_utf8()).sum();
            content.insert(byte, ch);
            cursor += 1;
            if let Some(closer) = FerriteApp::get_closing_bracket(ch) {
                if FerriteApp::should_insert_auto_closer(&content, cursor, ch) {
                    let at: usize = content.chars().take(cursor).map(|c| c.len_utf8()).sum();
                    content.insert(at, closer);
                }
            }
        }
        (content, cursor)
    }

    /// Raw path: same decisions as `FerriteEditor::handle_auto_close`, which
    /// evaluates the guard on the current line only.
    fn simulate_raw_auto_close(input: &str) -> (String, usize) {
        let mut content = String::new();
        let mut cursor = 0usize;
        for ch in input.chars() {
            if ch == '\n' || ch == '\r' {
                let byte: usize = content.chars().take(cursor).map(|c| c.len_utf8()).sum();
                content.insert(byte, ch);
                cursor += 1;
                continue;
            }
            let line_start = content[..content
                .char_indices()
                .nth(cursor)
                .map(|(b, _)| b)
                .unwrap_or(content.len())]
                .rfind(['\n', '\r'])
                .map(|b| content[..b].chars().count() + 1)
                .unwrap_or(0);
            let col = cursor - line_start;
            let next = content.chars().nth(cursor);
            if next == Some(ch) && FerriteApp::is_closing_bracket(ch) {
                cursor += 1;
                continue;
            }
            if let Some(closer) = FerriteApp::get_closing_bracket(ch) {
                let line_end = content
                    .chars()
                    .skip(line_start)
                    .position(|c| c == '\n' || c == '\r')
                    .map(|n| line_start + n)
                    .unwrap_or(content.chars().count());
                let mut line: String = content
                    .chars()
                    .skip(line_start)
                    .take(line_end - line_start)
                    .collect();
                let at: usize = line.chars().take(col).map(|c| c.len_utf8()).sum();
                line.insert(at, ch);
                if FerriteApp::should_insert_auto_closer(&line, col + 1, ch) {
                    let byte: usize = content.chars().take(cursor).map(|c| c.len_utf8()).sum();
                    content.insert_str(byte, &format!("{ch}{closer}"));
                    cursor += 1;
                    continue;
                }
            }
            let byte: usize = content.chars().take(cursor).map(|c| c.len_utf8()).sum();
            content.insert(byte, ch);
            cursor += 1;
        }
        (content, cursor)
    }

    #[test]
    fn mermaid_fence_char_by_char_raw_and_split_keep_one_closer() {
        let typed = "```mermaid\nflowchart TD\n";
        let (split_content, split_caret) = simulate_split_auto_close(typed);
        let (raw_content, raw_caret) = simulate_raw_auto_close(typed);

        assert_eq!(split_content, typed);
        assert_eq!(raw_content, typed);
        assert_eq!(split_content.chars().count(), typed.chars().count());
        assert_eq!(raw_content.chars().count(), typed.chars().count());
        assert_eq!(split_caret, typed.chars().count());
        assert_eq!(raw_caret, typed.chars().count());
        assert_eq!(split_content.matches('`').count(), 3);
        assert_eq!(raw_content.matches('`').count(), 3);
    }

    #[test]
    fn paren_auto_close_places_caret_inside_and_type_through_skips() {
        for simulate in [simulate_split_auto_close, simulate_raw_auto_close] {
            let (content, caret) = simulate("(");
            assert_eq!(content, "()");
            assert_eq!(content.chars().count(), 2);
            assert_eq!(caret, 1, "caret sits between the pair");

            let (content, caret) = simulate("()");
            assert_eq!(content, "()");
            assert_eq!(content.chars().count(), 2);
            assert_eq!(caret, 2, "typed closer skips the existing one");
        }
    }
}
