//! Keyboard input handling for FerriteEditor.
//!
//! This module handles keyboard events including cursor movement,
//! text insertion, deletion operations, and text selection.

use egui::{Key, Modifiers};

use super::super::buffer::TextBuffer;
use super::super::cursor::{Cursor, Selection};
use super::super::grapheme;
use super::super::view::ViewState;
use super::{InputHandler, InputResult};

/// Handles a key press event.
pub(crate) fn handle_key_press(
    key: Key,
    modifiers: &Modifiers,
    buffer: &mut TextBuffer,
    cursor: &mut Cursor,
    view: &mut ViewState,
) -> InputResult {
    match key {
        // Enter key - insert newline
        Key::Enter => {
            insert_text(buffer, cursor, "\n");
            InputResult::TextChanged
        }

        // Backspace - delete character before cursor
        Key::Backspace => {
            if delete_backward(buffer, cursor) {
                InputResult::TextChanged
            } else {
                InputResult::NoChange
            }
        }

        // Delete - delete character after cursor
        Key::Delete => {
            if delete_forward(buffer, cursor) {
                InputResult::TextChanged
            } else {
                InputResult::NoChange
            }
        }

        // Arrow keys - cursor movement
        Key::ArrowLeft => {
            move_cursor_left(buffer, cursor, modifiers.ctrl || modifiers.command);
            InputResult::CursorMoved
        }
        Key::ArrowRight => {
            move_cursor_right(buffer, cursor, modifiers.ctrl || modifiers.command);
            InputResult::CursorMoved
        }
        Key::ArrowUp => {
            // Use visual row movement when wrap is enabled
            if view.is_wrap_enabled() {
                move_cursor_up_visual(buffer, cursor, view);
            } else {
                move_cursor_up(buffer, cursor);
            }
            InputResult::CursorMoved
        }
        Key::ArrowDown => {
            // Use visual row movement when wrap is enabled
            if view.is_wrap_enabled() {
                move_cursor_down_visual(buffer, cursor, view);
            } else {
                move_cursor_down(buffer, cursor);
            }
            InputResult::CursorMoved
        }

        // Home/End - line start/end or document start/end with Ctrl
        Key::Home => {
            if modifiers.ctrl || modifiers.command {
                // Ctrl+Home: go to document start
                cursor.line = 0;
                cursor.column = 0;
            } else {
                // Home: go to line start
                cursor.column = 0;
            }
            InputResult::CursorMoved
        }
        Key::End => {
            if modifiers.ctrl || modifiers.command {
                // Ctrl+End: go to document end
                let last_line = buffer.line_count().saturating_sub(1);
                cursor.line = last_line;
                cursor.column = InputHandler::line_length(buffer, last_line);
            } else {
                // End: go to line end
                cursor.column = InputHandler::line_length(buffer, cursor.line);
            }
            InputResult::CursorMoved
        }

        // Page Up/Down - scroll by viewport
        Key::PageUp => {
            page_up(buffer, cursor, view);
            InputResult::PageMoved
        }
        Key::PageDown => {
            page_down(buffer, cursor, view);
            InputResult::PageMoved
        }

        _ => InputResult::NoChange,
    }
}

/// Handles a key press event with selection support.
pub(crate) fn handle_key_press_with_selection(
    key: Key,
    modifiers: &Modifiers,
    buffer: &mut TextBuffer,
    selection: &mut Selection,
    view: &mut ViewState,
) -> InputResult {
    let shift = modifiers.shift;
    let ctrl_or_cmd = modifiers.ctrl || modifiers.command;

    match key {
        // Enter key - insert newline (delete selection first)
        Key::Enter => {
            // Delete selection first if any
            if selection.is_range() {
                let (start, end) = selection.ordered();
                let start_pos = InputHandler::cursor_to_char_pos(buffer, &start);
                let end_pos = InputHandler::cursor_to_char_pos(buffer, &end);
                buffer.remove(start_pos, end_pos - start_pos);
                *selection = Selection::collapsed(start);
            }

            let mut cursor = selection.head;
            insert_text(buffer, &mut cursor, "\n");
            *selection = Selection::collapsed(cursor);
            InputResult::TextChanged
        }

        // Backspace - delete selection or character before cursor
        Key::Backspace => {
            if selection.is_range() {
                // Delete selection
                let (start, end) = selection.ordered();
                let start_pos = InputHandler::cursor_to_char_pos(buffer, &start);
                let end_pos = InputHandler::cursor_to_char_pos(buffer, &end);
                buffer.remove(start_pos, end_pos - start_pos);
                *selection = Selection::collapsed(start);
                InputResult::TextChanged
            } else {
                let mut cursor = selection.head;
                if delete_backward(buffer, &mut cursor) {
                    *selection = Selection::collapsed(cursor);
                    InputResult::TextChanged
                } else {
                    InputResult::NoChange
                }
            }
        }

        // Delete - delete selection or character after cursor
        Key::Delete => {
            if selection.is_range() {
                // Delete selection
                let (start, end) = selection.ordered();
                let start_pos = InputHandler::cursor_to_char_pos(buffer, &start);
                let end_pos = InputHandler::cursor_to_char_pos(buffer, &end);
                buffer.remove(start_pos, end_pos - start_pos);
                *selection = Selection::collapsed(start);
                InputResult::TextChanged
            } else {
                let mut cursor = selection.head;
                if delete_forward(buffer, &mut cursor) {
                    *selection = Selection::collapsed(cursor);
                    InputResult::TextChanged
                } else {
                    InputResult::NoChange
                }
            }
        }

        // Arrow keys - cursor movement with optional selection extension
        Key::ArrowLeft => {
            let mut new_cursor = selection.head;
            move_cursor_left(buffer, &mut new_cursor, ctrl_or_cmd);

            if shift {
                // Extend selection
                *selection = selection.with_head(new_cursor);
            } else if selection.is_range() {
                // Collapse to start of selection
                *selection = Selection::collapsed(selection.start_pos());
            } else {
                *selection = Selection::collapsed(new_cursor);
            }
            InputResult::CursorMoved
        }
        Key::ArrowRight => {
            let mut new_cursor = selection.head;
            move_cursor_right(buffer, &mut new_cursor, ctrl_or_cmd);

            if shift {
                // Extend selection
                *selection = selection.with_head(new_cursor);
            } else if selection.is_range() {
                // Collapse to end of selection
                *selection = Selection::collapsed(selection.end_pos());
            } else {
                *selection = Selection::collapsed(new_cursor);
            }
            InputResult::CursorMoved
        }
        Key::ArrowUp => {
            let mut new_cursor = selection.head;
            if view.is_wrap_enabled() {
                move_cursor_up_visual(buffer, &mut new_cursor, view);
            } else {
                move_cursor_up(buffer, &mut new_cursor);
            }

            if shift {
                *selection = selection.with_head(new_cursor);
            } else {
                *selection = Selection::collapsed(new_cursor);
            }
            InputResult::CursorMoved
        }
        Key::ArrowDown => {
            let mut new_cursor = selection.head;
            if view.is_wrap_enabled() {
                move_cursor_down_visual(buffer, &mut new_cursor, view);
            } else {
                move_cursor_down(buffer, &mut new_cursor);
            }

            if shift {
                *selection = selection.with_head(new_cursor);
            } else {
                *selection = Selection::collapsed(new_cursor);
            }
            InputResult::CursorMoved
        }

        // Home/End - line start/end or document start/end
        Key::Home => {
            let new_cursor = if ctrl_or_cmd {
                // Ctrl+Home: go to document start
                Cursor::new(0, 0)
            } else {
                // Home: go to line start
                Cursor::new(selection.head.line, 0)
            };

            if shift {
                *selection = selection.with_head(new_cursor);
            } else {
                *selection = Selection::collapsed(new_cursor);
            }
            InputResult::CursorMoved
        }
        Key::End => {
            let new_cursor = if ctrl_or_cmd {
                // Ctrl+End: go to document end
                let last_line = buffer.line_count().saturating_sub(1);
                let last_col = InputHandler::line_length(buffer, last_line);
                Cursor::new(last_line, last_col)
            } else {
                // End: go to line end
                let line_len = InputHandler::line_length(buffer, selection.head.line);
                Cursor::new(selection.head.line, line_len)
            };

            if shift {
                *selection = selection.with_head(new_cursor);
            } else {
                *selection = Selection::collapsed(new_cursor);
            }
            InputResult::CursorMoved
        }

        // Page Up/Down - scroll by viewport
        Key::PageUp => {
            let mut cursor = selection.head;
            page_up(buffer, &mut cursor, view);

            if shift {
                *selection = selection.with_head(cursor);
            } else {
                *selection = Selection::collapsed(cursor);
            }
            InputResult::PageMoved
        }
        Key::PageDown => {
            let mut cursor = selection.head;
            page_down(buffer, &mut cursor, view);

            if shift {
                *selection = selection.with_head(cursor);
            } else {
                *selection = Selection::collapsed(cursor);
            }
            InputResult::PageMoved
        }

        _ => InputResult::NoChange,
    }
}

/// Inserts text at the current cursor position.
pub(crate) fn insert_text(buffer: &mut TextBuffer, cursor: &mut Cursor, text: &str) {
    let char_pos = InputHandler::cursor_to_char_pos(buffer, cursor);
    buffer.insert(char_pos, text);

    // Update cursor position after insert
    // Count newlines and characters to determine new position
    let mut new_line = cursor.line;
    let mut new_col = cursor.column;

    for ch in text.chars() {
        if ch == '\n' {
            new_line += 1;
            new_col = 0;
        } else {
            new_col += 1;
        }
    }

    cursor.line = new_line;
    cursor.column = new_col;
}

/// Deletes the grapheme cluster before the cursor (backspace).
/// Returns true if anything was deleted.
fn delete_backward(buffer: &mut TextBuffer, cursor: &mut Cursor) -> bool {
    if cursor.column > 0 {
        let prev_col = if let Some(line) = buffer.get_line(cursor.line) {
            let stripped = grapheme::line_text_stripped(&line);
            grapheme::prev_grapheme_boundary(stripped, cursor.column)
        } else {
            cursor.column.saturating_sub(1)
        };
        let chars_to_delete = cursor.column - prev_col;
        let char_pos = InputHandler::cursor_to_char_pos(buffer, cursor);
        buffer.remove(char_pos - chars_to_delete, chars_to_delete);
        cursor.column = prev_col;
        true
    } else if cursor.line > 0 {
        // At start of line — join with previous line (remove newline)
        let prev_line_len = InputHandler::line_length(buffer, cursor.line - 1);
        let char_pos = InputHandler::cursor_to_char_pos(buffer, cursor);
        buffer.remove(char_pos - 1, 1);
        cursor.line -= 1;
        cursor.column = prev_line_len;
        true
    } else {
        false
    }
}

/// Deletes the grapheme cluster after the cursor (delete key).
/// Returns true if anything was deleted.
fn delete_forward(buffer: &mut TextBuffer, cursor: &mut Cursor) -> bool {
    let char_pos = InputHandler::cursor_to_char_pos(buffer, cursor);
    if char_pos >= buffer.len() {
        return false;
    }

    let line_len = InputHandler::line_length(buffer, cursor.line);
    if cursor.column < line_len {
        let chars_to_delete = if let Some(line) = buffer.get_line(cursor.line) {
            let stripped = grapheme::line_text_stripped(&line);
            grapheme::next_grapheme_boundary(stripped, cursor.column) - cursor.column
        } else {
            1
        };
        buffer.remove(char_pos, chars_to_delete);
    } else {
        // At end of line — remove newline to join lines
        buffer.remove(char_pos, 1);
    }
    true
}

/// Moves cursor left by one grapheme cluster (or word with Ctrl).
fn move_cursor_left(buffer: &TextBuffer, cursor: &mut Cursor, word_mode: bool) {
    if word_mode {
        move_cursor_word_left(buffer, cursor);
    } else if cursor.column > 0 {
        if let Some(line) = buffer.get_line(cursor.line) {
            let stripped = grapheme::line_text_stripped(&line);
            cursor.column = grapheme::prev_grapheme_boundary(stripped, cursor.column);
        } else {
            cursor.column = cursor.column.saturating_sub(1);
        }
    } else if cursor.line > 0 {
        cursor.line -= 1;
        cursor.column = InputHandler::line_length(buffer, cursor.line);
    }
}

/// Moves cursor right by one grapheme cluster (or word with Ctrl).
fn move_cursor_right(buffer: &TextBuffer, cursor: &mut Cursor, word_mode: bool) {
    if word_mode {
        move_cursor_word_right(buffer, cursor);
    } else {
        let line_len = InputHandler::line_length(buffer, cursor.line);
        if cursor.column < line_len {
            if let Some(line) = buffer.get_line(cursor.line) {
                let stripped = grapheme::line_text_stripped(&line);
                cursor.column = grapheme::next_grapheme_boundary(stripped, cursor.column);
            } else {
                cursor.column += 1;
            }
        } else if cursor.line < buffer.line_count().saturating_sub(1) {
            cursor.line += 1;
            cursor.column = 0;
        }
    }
}

/// Moves cursor up by one line (or visual row if wrap is enabled).
fn move_cursor_up(buffer: &TextBuffer, cursor: &mut Cursor) {
    if cursor.line > 0 {
        cursor.line -= 1;
        // Clamp column to line length
        let line_len = InputHandler::line_length(buffer, cursor.line);
        cursor.column = cursor.column.min(line_len);
    } else {
        // Top of the document: Up means "go to the start of this line", the
        // classic Windows/Notepad behaviour. Doing nothing looks like a lost
        // keypress when the caret sits mid-line.
        cursor.column = 0;
    }
}

/// Moves cursor down by one line (or visual row if wrap is enabled).
fn move_cursor_down(buffer: &TextBuffer, cursor: &mut Cursor) {
    let last_line = buffer.line_count().saturating_sub(1);
    if cursor.line < last_line {
        cursor.line += 1;
        // Clamp column to line length
        let line_len = InputHandler::line_length(buffer, cursor.line);
        cursor.column = cursor.column.min(line_len);
    } else {
        // Bottom of the document: Down means "go to the end of this line".
        cursor.column = InputHandler::line_length(buffer, cursor.line);
    }
}

/// Moves cursor up by one visual row, respecting word wrap.
///
/// This is the fallback for callers that do not have a galley. It estimates
/// rows by splitting the line into equal character counts, which drifts once
/// words wrap at different lengths. The editor widget uses
/// [`step_wrapped_vertical`] instead.
///
/// # Arguments
/// * `buffer` - The text buffer
/// * `cursor` - The cursor to move
/// * `view` - The view state containing wrap information
pub fn move_cursor_up_visual(buffer: &TextBuffer, cursor: &mut Cursor, view: &ViewState) {
    if !view.is_wrap_enabled() {
        // Fall back to logical line movement
        move_cursor_up(buffer, cursor);
        return;
    }

    let visual_rows = view.get_visual_rows(cursor.line);
    if visual_rows <= 1 {
        // Only one visual row in this line, move to previous logical line
        move_cursor_up(buffer, cursor);
    } else {
        // Estimate which visual row we're on based on column position
        // This is a simplified approach - for more accuracy, we'd need the actual galley
        let line_len = InputHandler::line_length(buffer, cursor.line);
        if line_len == 0 {
            move_cursor_up(buffer, cursor);
            return;
        }

        // Estimate characters per visual row
        let chars_per_row = (line_len + visual_rows - 1) / visual_rows;
        let current_visual_row = cursor.column / chars_per_row.max(1);

        if current_visual_row > 0 {
            // Move up within the same logical line
            let new_col =
                (current_visual_row - 1) * chars_per_row + (cursor.column % chars_per_row.max(1));
            cursor.column = new_col.min(line_len);
        } else {
            // At top visual row, move to previous logical line
            if cursor.line > 0 {
                cursor.line -= 1;
                let prev_line_len = InputHandler::line_length(buffer, cursor.line);
                let prev_visual_rows = view.get_visual_rows(cursor.line);

                if prev_visual_rows > 1 {
                    // Move to the last visual row of previous line
                    let chars_per_row = (prev_line_len + prev_visual_rows - 1) / prev_visual_rows;
                    let last_row_start = (prev_visual_rows - 1) * chars_per_row;
                    cursor.column = (last_row_start + (cursor.column % chars_per_row.max(1)))
                        .min(prev_line_len);
                } else {
                    cursor.column = cursor.column.min(prev_line_len);
                }
            } else {
                // First visual row of the document: Up goes to line start.
                cursor.column = 0;
            }
        }
    }
}

/// Moves cursor down by one visual row, respecting word wrap.
///
/// Fallback for callers without a galley. See [`move_cursor_up_visual`].
///
/// # Arguments
/// * `buffer` - The text buffer
/// * `cursor` - The cursor to move
/// * `view` - The view state containing wrap information
pub fn move_cursor_down_visual(buffer: &TextBuffer, cursor: &mut Cursor, view: &ViewState) {
    if !view.is_wrap_enabled() {
        // Fall back to logical line movement
        move_cursor_down(buffer, cursor);
        return;
    }

    let visual_rows = view.get_visual_rows(cursor.line);
    let line_len = InputHandler::line_length(buffer, cursor.line);

    if visual_rows <= 1 || line_len == 0 {
        // Only one visual row in this line, move to next logical line
        move_cursor_down(buffer, cursor);
    } else {
        // Estimate which visual row we're on
        let chars_per_row = (line_len + visual_rows - 1) / visual_rows;
        let current_visual_row = cursor.column / chars_per_row.max(1);

        if current_visual_row < visual_rows - 1 {
            // Move down within the same logical line
            let new_col =
                (current_visual_row + 1) * chars_per_row + (cursor.column % chars_per_row.max(1));
            cursor.column = new_col.min(line_len);
        } else {
            // At bottom visual row, move to next logical line
            let last_line = buffer.line_count().saturating_sub(1);
            if cursor.line < last_line {
                cursor.line += 1;
                let next_line_len = InputHandler::line_length(buffer, cursor.line);
                // Try to maintain column position within the first row
                cursor.column = (cursor.column % chars_per_row.max(1)).min(next_line_len);
            } else {
                // Last visual row of the document: Down goes to line end.
                cursor.column = line_len;
            }
        }
    }
}

/// A caret on a wrapped line.
///
/// `prefer_next_row` is egui's wrap-boundary flag. The character index at the
/// end of one visual row is the same index as the start of the next row.
/// Painting that index with the flag clear draws the caret on the upper row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WrappedCursor {
    pub column: usize,
    pub prefer_next_row: bool,
}

/// One visual step inside a single logical line's galley.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WrappedVerticalStep {
    /// The caret stays on this logical line.
    SameLine(WrappedCursor),
    /// The caret is already on the first visual row.
    PreviousLine,
    /// The caret is already on the last visual row.
    NextLine,
}

/// Pixel x of a caret inside a galley, in galley space.
pub(crate) fn caret_x_in_galley(
    galley: &egui::Galley,
    column: usize,
    prefer_next_row: bool,
) -> f32 {
    let ccursor = egui::text::CCursor {
        index: column,
        prefer_next_row,
    };
    galley.pos_from_cursor(ccursor).min.x
}

/// Moves one visual row up or down inside `galley`, keeping `goal_x`.
///
/// `goal_x` is the pixel column from the first Up or Down in a run. Later
/// steps must pass that same x, not the x of a row that clamped the caret.
pub(crate) fn step_wrapped_vertical(
    galley: &egui::Galley,
    column: usize,
    prefer_next_row: bool,
    goal_x: f32,
    up: bool,
) -> WrappedVerticalStep {
    if galley.rows.len() <= 1 {
        return if up {
            WrappedVerticalStep::PreviousLine
        } else {
            WrappedVerticalStep::NextLine
        };
    }

    let row = row_for_column(galley, column, prefer_next_row);
    if up {
        if row == 0 {
            WrappedVerticalStep::PreviousLine
        } else {
            WrappedVerticalStep::SameLine(cursor_on_row(galley, row - 1, goal_x))
        }
    } else if row + 1 >= galley.rows.len() {
        WrappedVerticalStep::NextLine
    } else {
        WrappedVerticalStep::SameLine(cursor_on_row(galley, row + 1, goal_x))
    }
}

/// Caret at `goal_x` on the first visual row.
pub(crate) fn cursor_on_first_row(galley: &egui::Galley, goal_x: f32) -> WrappedCursor {
    cursor_on_edge_row(galley, goal_x, false)
}

/// Caret at `goal_x` on the last visual row.
pub(crate) fn cursor_on_last_row(galley: &egui::Galley, goal_x: f32) -> WrappedCursor {
    cursor_on_edge_row(galley, goal_x, true)
}

/// Keeps a galley hit on a grapheme boundary without dropping wrap affinity
/// when the index was already on one.
pub(crate) fn with_snapped_column(
    galley: &egui::Galley,
    raw: WrappedCursor,
    snapped: usize,
) -> WrappedCursor {
    if snapped == raw.column || galley.rows.is_empty() {
        return WrappedCursor {
            column: snapped,
            prefer_next_row: raw.prefer_next_row && snapped == raw.column,
        };
    }
    let ccursor = egui::text::CCursor {
        index: snapped,
        prefer_next_row: true,
    };
    let row = galley.layout_from_cursor(ccursor).row;
    let row_start = row_char_start(galley, row);
    WrappedCursor {
        column: snapped,
        prefer_next_row: row > 0 && snapped == row_start,
    }
}

fn cursor_on_edge_row(galley: &egui::Galley, goal_x: f32, last: bool) -> WrappedCursor {
    if galley.rows.is_empty() {
        return WrappedCursor {
            column: 0,
            prefer_next_row: false,
        };
    }
    let row = if last { galley.rows.len() - 1 } else { 0 };
    cursor_on_row(galley, row, goal_x)
}

fn cursor_on_row(galley: &egui::Galley, row_idx: usize, goal_x: f32) -> WrappedCursor {
    let row = &galley.rows[row_idx];
    let column_in_row = row.char_at(goal_x - row.pos.x);
    let column = row_char_start(galley, row_idx) + column_in_row;
    // A hit in the middle of the row (including its first character) belongs
    // to this row. A hit past the last glyph belongs at the end of this row,
    // which is the same index as the start of the next one.
    let prefer_next_row = column_in_row < row.char_count_excluding_newline();
    WrappedCursor {
        column,
        prefer_next_row,
    }
}

fn row_for_column(galley: &egui::Galley, column: usize, prefer_next_row: bool) -> usize {
    let ccursor = egui::text::CCursor {
        index: column,
        prefer_next_row,
    };
    galley
        .layout_from_cursor(ccursor)
        .row
        .min(galley.rows.len().saturating_sub(1))
}

fn row_char_start(galley: &egui::Galley, row_idx: usize) -> usize {
    galley
        .rows
        .iter()
        .take(row_idx)
        .map(|row| row.char_count_including_newline())
        .sum()
}

/// Moves cursor left by one word.
fn move_cursor_word_left(buffer: &TextBuffer, cursor: &mut Cursor) {
    // If at start of line, move to end of previous line
    if cursor.column == 0 {
        if cursor.line > 0 {
            cursor.line -= 1;
            cursor.column = InputHandler::line_length(buffer, cursor.line);
        }
        return;
    }

    // Get line content
    if let Some(line) = buffer.get_line(cursor.line) {
        let line = line.trim_end_matches(['\r', '\n']);
        let chars: Vec<char> = line.chars().collect();

        // Skip whitespace going backward
        let mut col = cursor.column.min(chars.len());
        while col > 0 && chars.get(col - 1).map_or(false, |c| c.is_whitespace()) {
            col -= 1;
        }

        // Skip non-whitespace going backward (the word)
        while col > 0 && chars.get(col - 1).map_or(false, |c| !c.is_whitespace()) {
            col -= 1;
        }

        cursor.column = col;
    }
}

/// Moves cursor right by one word.
fn move_cursor_word_right(buffer: &TextBuffer, cursor: &mut Cursor) {
    let line_len = InputHandler::line_length(buffer, cursor.line);

    // If at end of line, move to start of next line
    if cursor.column >= line_len {
        let last_line = buffer.line_count().saturating_sub(1);
        if cursor.line < last_line {
            cursor.line += 1;
            cursor.column = 0;
        }
        return;
    }

    // Get line content
    if let Some(line) = buffer.get_line(cursor.line) {
        let line = line.trim_end_matches(['\r', '\n']);
        let chars: Vec<char> = line.chars().collect();

        // Skip non-whitespace going forward (the word)
        let mut col = cursor.column;
        while col < chars.len() && !chars[col].is_whitespace() {
            col += 1;
        }

        // Skip whitespace going forward
        while col < chars.len() && chars[col].is_whitespace() {
            col += 1;
        }

        cursor.column = col;
    }
}

/// Lines of overlap between two successive pages.
///
/// The caret keeps its position on screen and one line is shared between
/// pages, so no reading line is scrolled past unseen — the convention every
/// other editor uses.
const PAGE_OVERLAP_LINES: f32 = 1.0;

/// Moves cursor up by one page.
fn page_up(buffer: &TextBuffer, cursor: &mut Cursor, view: &mut ViewState) {
    page_move(buffer, cursor, view, -1.0);
}

/// Moves cursor down by one page.
fn page_down(buffer: &TextBuffer, cursor: &mut Cursor, view: &mut ViewState) {
    page_move(buffer, cursor, view, 1.0);
}

/// Paging in pixels, not in lines.
///
/// The old implementation stepped `visible_lines` logical lines and scrolled by
/// `visible_lines * line_height`. That only lines up when every line is exactly
/// `line_height` tall, which is false as soon as word wrap is on (wrapped lines
/// are measured from their galley, and the two numbers disagree), so the caret
/// and the viewport drifted apart and a page could land with the caret anywhere.
///
/// Here the scroll target is the current offset ± one viewport, and the caret
/// is placed at the same screen position it had before the jump, which keeps
/// caret and viewport in step whatever the line heights are.
fn page_move(buffer: &TextBuffer, cursor: &mut Cursor, view: &mut ViewState, direction: f32) {
    let total_lines = buffer.line_count();
    if total_lines == 0 || view.viewport_height() <= 0.0 || view.line_height() <= 0.0 {
        return;
    }

    let viewport = view.viewport_height();
    let line_height = view.line_height();
    let page_px = (viewport - PAGE_OVERLAP_LINES * line_height).max(line_height);
    let current = view.current_scroll_y();
    let content_height = view.total_content_height(total_lines);
    let max_scroll = (content_height - viewport).max(0.0);
    let target = (current + direction * page_px).clamp(0.0, max_scroll);
    let scrolled = (target - current).abs() >= 0.5;

    // Keep the caret where it was on screen; when the view cannot scroll any
    // further, park it on the far edge of the viewport instead so the page key
    // still moves the caret to the end (or start) of what is on screen.
    let bottom_slot = (viewport - line_height).max(0.0);

    // When the caret is inside a wrapped line taller than the viewport, the
    // line's top is not where the caret sits. Approximate the caret's row from
    // its column so paging keeps it on the same screen row instead of pulling
    // it back to the top of the logical line.
    let cursor_line_len = InputHandler::line_length(buffer, cursor.line);
    let cursor_line_top = view.get_line_y_offset(cursor.line);
    let cursor_line_height = view.get_line_height(cursor.line);
    let caret_y = if cursor_line_height > viewport && cursor_line_len > 0 {
        let rows = view.get_visual_rows(cursor.line).max(1) as f32;
        let row = ((cursor.column.min(cursor_line_len) as f32 / cursor_line_len as f32) * rows)
            .floor()
            .min(rows - 1.0);
        cursor_line_top + row * (cursor_line_height / rows)
    } else {
        cursor_line_top
    };

    let caret_on_screen = if scrolled {
        (caret_y - current).clamp(0.0, bottom_slot)
    } else if direction > 0.0 {
        bottom_slot
    } else {
        0.0
    };

    let new_y = (target + caret_on_screen).clamp(0.0, content_height);
    let new_line = view
        .y_offset_to_line(new_y, total_lines)
        .min(total_lines.saturating_sub(1));

    view.scroll_to_absolute(target, total_lines);
    cursor.line = new_line;

    // Place the caret on the visual row that sits at `new_y`. For an ordinary
    // line the column is simply clamped; for a tall wrapped line the logical
    // index alone would leave the caret at the line's top, off-screen.
    let line_len = InputHandler::line_length(buffer, new_line);
    let new_line_top = view.get_line_y_offset(new_line);
    let new_line_height = view.get_line_height(new_line);
    if new_line_height > viewport && line_len > 0 {
        let rows = view.get_visual_rows(new_line).max(1) as f32;
        let row = ((new_y - new_line_top) / (new_line_height / rows))
            .floor()
            .clamp(0.0, rows - 1.0);
        let column = ((row / rows) * line_len as f32).round() as usize;
        // A proportional offset can land inside a grapheme cluster (a base
        // character plus its combining mark). Snap to the nearer boundary so
        // typing does not split the cluster, matching the Right-arrow path.
        let column = snap_to_grapheme_boundary(buffer, new_line, column.min(line_len));
        cursor.column = column;
    } else {
        cursor.column = cursor.column.min(line_len);
    }
}

/// Snaps a character column to the nearest grapheme-cluster boundary.
///
/// Paging derives its column from a proportional pixel offset, which can land
/// between a base character and its combining mark. Inserting there would
/// attach the mark to the typed text.
pub(crate) fn snap_to_grapheme_boundary(buffer: &TextBuffer, line: usize, column: usize) -> usize {
    let Some(text) = buffer.get_line(line) else {
        return column;
    };
    let stripped = grapheme::line_text_stripped(&text);
    let char_count = stripped.chars().count();
    let column = column.min(char_count);
    // Already on a boundary: keep the column. `prev`/`next` return the
    // neighbouring boundaries, so without this an ASCII caret would shift
    // one character on every snap.
    if grapheme::is_grapheme_boundary(stripped, column) {
        return column;
    }
    let prev = grapheme::prev_grapheme_boundary(stripped, column);
    let next = grapheme::next_grapheme_boundary(stripped, column);
    if column - prev <= next - column {
        prev
    } else {
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_buffer(content: &str) -> TextBuffer {
        TextBuffer::from_string(content)
    }

    #[test]
    fn test_insert_newline() {
        let mut buffer = create_test_buffer("HelloWorld");
        let mut cursor = Cursor::new(0, 5);
        let mut view = ViewState::new();

        let result = handle_key_press(
            Key::Enter,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(result, InputResult::TextChanged);
        assert_eq!(buffer.to_string(), "Hello\nWorld");
        assert_eq!(cursor.line, 1);
        assert_eq!(cursor.column, 0);
    }

    #[test]
    fn test_backspace_within_line() {
        let mut buffer = create_test_buffer("Hello");
        let mut cursor = Cursor::new(0, 5);
        let mut view = ViewState::new();

        let result = handle_key_press(
            Key::Backspace,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(result, InputResult::TextChanged);
        assert_eq!(buffer.to_string(), "Hell");
        assert_eq!(cursor.column, 4);
    }

    #[test]
    fn test_backspace_joins_lines() {
        let mut buffer = create_test_buffer("Hello\nWorld");
        let mut cursor = Cursor::new(1, 0);
        let mut view = ViewState::new();

        handle_key_press(
            Key::Backspace,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(buffer.to_string(), "HelloWorld");
        assert_eq!(cursor.line, 0);
        assert_eq!(cursor.column, 5);
    }

    #[test]
    fn test_backspace_at_document_start() {
        let mut buffer = create_test_buffer("Hello");
        let mut cursor = Cursor::new(0, 0);
        let mut view = ViewState::new();

        let result = handle_key_press(
            Key::Backspace,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(result, InputResult::NoChange);
        assert_eq!(buffer.to_string(), "Hello");
    }

    #[test]
    fn test_delete_forward() {
        let mut buffer = create_test_buffer("Hello");
        let mut cursor = Cursor::new(0, 0);
        let mut view = ViewState::new();

        let result = handle_key_press(
            Key::Delete,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(result, InputResult::TextChanged);
        assert_eq!(buffer.to_string(), "ello");
        assert_eq!(cursor.column, 0);
    }

    #[test]
    fn test_delete_joins_lines() {
        let mut buffer = create_test_buffer("Hello\nWorld");
        let mut cursor = Cursor::new(0, 5);
        let mut view = ViewState::new();

        handle_key_press(
            Key::Delete,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(buffer.to_string(), "HelloWorld");
    }

    #[test]
    fn test_arrow_left() {
        let mut buffer = create_test_buffer("Hello");
        let mut cursor = Cursor::new(0, 3);
        let mut view = ViewState::new();

        let result = handle_key_press(
            Key::ArrowLeft,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(result, InputResult::CursorMoved);
        assert_eq!(cursor.column, 2);
    }

    #[test]
    fn test_arrow_left_wraps_to_previous_line() {
        let mut buffer = create_test_buffer("Hello\nWorld");
        let mut cursor = Cursor::new(1, 0);
        let mut view = ViewState::new();

        handle_key_press(
            Key::ArrowLeft,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(cursor.line, 0);
        assert_eq!(cursor.column, 5);
    }

    #[test]
    fn test_arrow_right() {
        let mut buffer = create_test_buffer("Hello");
        let mut cursor = Cursor::new(0, 2);
        let mut view = ViewState::new();

        handle_key_press(
            Key::ArrowRight,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(cursor.column, 3);
    }

    #[test]
    fn test_arrow_right_wraps_to_next_line() {
        let mut buffer = create_test_buffer("Hello\nWorld");
        let mut cursor = Cursor::new(0, 5);
        let mut view = ViewState::new();

        handle_key_press(
            Key::ArrowRight,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(cursor.line, 1);
        assert_eq!(cursor.column, 0);
    }

    #[test]
    fn test_arrow_up() {
        let mut buffer = create_test_buffer("Hello\nWorld");
        let mut cursor = Cursor::new(1, 3);
        let mut view = ViewState::new();

        handle_key_press(
            Key::ArrowUp,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(cursor.line, 0);
        assert_eq!(cursor.column, 3);
    }

    #[test]
    fn test_arrow_up_clamps_column() {
        let mut buffer = create_test_buffer("Hi\nWorld");
        let mut cursor = Cursor::new(1, 5);
        let mut view = ViewState::new();

        handle_key_press(
            Key::ArrowUp,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(cursor.line, 0);
        assert_eq!(cursor.column, 2); // "Hi" only has 2 chars
    }

    #[test]
    fn test_arrow_down() {
        let mut buffer = create_test_buffer("Hello\nWorld");
        let mut cursor = Cursor::new(0, 3);
        let mut view = ViewState::new();

        handle_key_press(
            Key::ArrowDown,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(cursor.line, 1);
        assert_eq!(cursor.column, 3);
    }

    #[test]
    fn test_home() {
        let mut buffer = create_test_buffer("Hello");
        let mut cursor = Cursor::new(0, 3);
        let mut view = ViewState::new();

        handle_key_press(
            Key::Home,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(cursor.column, 0);
    }

    #[test]
    fn test_ctrl_home() {
        let mut buffer = create_test_buffer("Hello\nWorld\nTest");
        let mut cursor = Cursor::new(2, 3);
        let mut view = ViewState::new();

        handle_key_press(
            Key::Home,
            &Modifiers::CTRL,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(cursor.line, 0);
        assert_eq!(cursor.column, 0);
    }

    #[test]
    fn test_end() {
        let mut buffer = create_test_buffer("Hello");
        let mut cursor = Cursor::new(0, 2);
        let mut view = ViewState::new();

        handle_key_press(
            Key::End,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(cursor.column, 5);
    }

    #[test]
    fn test_ctrl_end() {
        let mut buffer = create_test_buffer("Hello\nWorld\nTest");
        let mut cursor = Cursor::new(0, 0);
        let mut view = ViewState::new();

        handle_key_press(
            Key::End,
            &Modifiers::CTRL,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(cursor.line, 2);
        assert_eq!(cursor.column, 4); // "Test" has 4 chars
    }

    #[test]
    fn test_ctrl_arrow_left_word() {
        let mut buffer = create_test_buffer("Hello World Test");
        let mut cursor = Cursor::new(0, 11); // At "T" of "Test"
        let mut view = ViewState::new();

        handle_key_press(
            Key::ArrowLeft,
            &Modifiers::CTRL,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        // Should move to start of "World"
        assert_eq!(cursor.column, 6);
    }

    #[test]
    fn test_ctrl_arrow_right_word() {
        let mut buffer = create_test_buffer("Hello World Test");
        let mut cursor = Cursor::new(0, 0);
        let mut view = ViewState::new();

        handle_key_press(
            Key::ArrowRight,
            &Modifiers::CTRL,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        // Should move past "Hello " to start of "World"
        assert_eq!(cursor.column, 6);
    }

    #[test]
    fn test_page_down() {
        let content: String = (0..50).map(|i| format!("Line {i}\n")).collect();
        let mut buffer = create_test_buffer(&content);
        let mut cursor = Cursor::new(0, 0);
        let mut view = ViewState::new();
        view.update_viewport(200.0);
        view.set_line_height(20.0); // 10 visible lines

        handle_key_press(
            Key::PageDown,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        // One page = viewport minus the one line of overlap: 200 - 20 = 180px
        // = 9 lines, and the caret keeps its place at the top of the view.
        assert_eq!(cursor.line, 9);
        assert_eq!(view.current_scroll_y(), 180.0);
    }

    #[test]
    fn test_page_up() {
        let content: String = (0..50).map(|i| format!("Line {i}\n")).collect();
        let mut buffer = create_test_buffer(&content);
        let mut cursor = Cursor::new(30, 0);
        let mut view = ViewState::new();
        view.update_viewport(200.0);
        view.set_line_height(20.0); // 10 visible lines
        view.scroll_to_line(30);

        handle_key_press(
            Key::PageUp,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        // 600px - 180px = 420px, caret at the same screen offset.
        assert_eq!(cursor.line, 21);
        assert_eq!(view.current_scroll_y(), 420.0);
    }

    #[test]
    fn test_page_down_inside_line_taller_than_viewport() {
        // One logical line, wrapped to 30 rows (600px) in a 200px viewport.
        let mut buffer = create_test_buffer(&"x".repeat(1000));
        let mut cursor = Cursor::new(0, 0);
        let mut view = ViewState::new();
        view.update_viewport(200.0);
        view.set_line_height(20.0);
        view.enable_wrap(300.0);
        view.set_line_wrap_info(0, 30, 600.0);
        view.rebuild_height_cache(1);

        let result = handle_key_press(
            Key::PageDown,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(result, InputResult::PageMoved);
        assert_eq!(view.current_scroll_y(), 180.0);
        // The caret must land on the visual row at the new scroll position
        // (row 9 of 30), not stay at column 0 on the line's first row.
        assert!(
            (cursor.column as i32 - 300).abs() <= 5,
            "expected column ~300, got {}",
            cursor.column
        );
    }

    #[test]
    fn test_page_down_snaps_column_to_grapheme_boundary() {
        // 501 clusters of "e" + combining acute = 1002 characters. A
        // proportional column would land between the base and its mark.
        let mut buffer = create_test_buffer(&"e\u{0301}".repeat(501));
        let mut cursor = Cursor::new(0, 0);
        let mut view = ViewState::new();
        view.update_viewport(200.0);
        view.set_line_height(20.0);
        view.enable_wrap(300.0);
        view.set_line_wrap_info(0, 30, 600.0);
        view.rebuild_height_cache(1);

        handle_key_press(
            Key::PageDown,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(
            cursor.column % 2,
            0,
            "column {} splits a cluster",
            cursor.column
        );
    }

    #[test]
    fn test_snap_to_grapheme_boundary_keeps_ascii_boundary() {
        // Every column in plain ASCII text is a boundary. Snapping must leave
        // the input column exactly where it was; moving an ASCII caret one
        // character backwards was the reported bug.
        let buffer = create_test_buffer("hello world");
        for col in 0..=11 {
            assert_eq!(
                snap_to_grapheme_boundary(&buffer, 0, col),
                col,
                "column {col} moved"
            );
        }
    }

    #[test]
    fn test_snap_to_grapheme_boundary_snaps_inside_cluster() {
        // "a" + combining acute is one grapheme cluster of two characters,
        // followed by "b". Column 1 is inside the cluster.
        let buffer = create_test_buffer("a\u{0301}b");
        assert_eq!(snap_to_grapheme_boundary(&buffer, 0, 1), 0);
        // Column 2 is a real boundary and must be kept.
        assert_eq!(snap_to_grapheme_boundary(&buffer, 0, 2), 2);
    }

    #[test]
    fn test_page_down_keeps_caret_on_screen_at_document_end() {
        let content: String = (0..12).map(|i| format!("Line {i}\n")).collect();
        let mut buffer = create_test_buffer(&content);
        let mut cursor = Cursor::new(0, 0);
        let mut view = ViewState::new();
        view.update_viewport(200.0);
        view.set_line_height(20.0);

        // The document is only ~12 lines, so the view can barely scroll; the
        // caret must still move to the bottom of what is on screen.
        handle_key_press(
            Key::PageDown,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert!(cursor.line > 0);
        assert!(view.is_line_visible(cursor.line, buffer.line_count()));
    }

    #[test]
    fn test_arrow_up_at_top_of_document_goes_to_line_start() {
        let mut buffer = create_test_buffer("hello world\nsecond line\n");
        let mut cursor = Cursor::new(0, 7);

        handle_key_press(
            Key::ArrowUp,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut ViewState::new(),
        );

        assert_eq!(cursor.line, 0);
        assert_eq!(cursor.column, 0);
    }

    #[test]
    fn test_arrow_down_at_bottom_of_document_goes_to_line_end() {
        let mut buffer = create_test_buffer("first line\nhello world");
        let mut cursor = Cursor::new(1, 3);

        handle_key_press(
            Key::ArrowDown,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut ViewState::new(),
        );

        assert_eq!(cursor.line, 1);
        assert_eq!(cursor.column, 11); // end of "hello world"
    }

    // The wrap-aware variants route through the same edge handling; these
    // tests pin that so a future change to the visual path cannot quietly
    // reintroduce the swallowed keypress.

    #[test]
    fn test_arrow_up_visual_at_top_of_document_goes_to_line_start() {
        let mut buffer = create_test_buffer("hello world\nsecond line\n");
        let mut cursor = Cursor::new(0, 7);
        let mut view = ViewState::new();
        view.enable_wrap(400.0);

        handle_key_press(
            Key::ArrowUp,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(cursor.line, 0);
        assert_eq!(cursor.column, 0);
    }

    #[test]
    fn test_arrow_down_visual_at_bottom_of_document_goes_to_line_end() {
        // No trailing newline: "hello world" is the last line (a trailing \n
        // would add an empty line, and Down would move into it instead).
        let mut buffer = create_test_buffer("first line\nhello world");
        let mut cursor = Cursor::new(1, 3);
        let mut view = ViewState::new();
        view.enable_wrap(400.0);

        handle_key_press(
            Key::ArrowDown,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );

        assert_eq!(cursor.line, 1);
        assert_eq!(cursor.column, 11);
    }

    // ── Grapheme-cluster-aware tests ───────────────────────────────────

    #[test]
    fn test_arrow_right_emoji_zwj_family() {
        // 👨‍👩‍👧 = 5 chars, 1 grapheme cluster
        let mut buffer = create_test_buffer("👨\u{200D}👩\u{200D}👧");
        let mut cursor = Cursor::new(0, 0);
        let mut view = ViewState::new();

        handle_key_press(
            Key::ArrowRight,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );
        assert_eq!(cursor.column, 5, "should skip entire ZWJ family emoji");
    }

    #[test]
    fn test_arrow_left_emoji_zwj_family() {
        let mut buffer = create_test_buffer("👨\u{200D}👩\u{200D}👧");
        let mut cursor = Cursor::new(0, 5);
        let mut view = ViewState::new();

        handle_key_press(
            Key::ArrowLeft,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );
        assert_eq!(
            cursor.column, 0,
            "should jump back over entire ZWJ family emoji"
        );
    }

    #[test]
    fn test_backspace_deletes_entire_emoji_cluster() {
        let mut buffer = create_test_buffer("a👨\u{200D}👩\u{200D}👧b");
        let mut cursor = Cursor::new(0, 6); // right after the emoji
        let mut view = ViewState::new();

        handle_key_press(
            Key::Backspace,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );
        assert_eq!(buffer.to_string(), "ab");
        assert_eq!(cursor.column, 1);
    }

    #[test]
    fn test_delete_removes_entire_emoji_cluster() {
        let mut buffer = create_test_buffer("a👨\u{200D}👩\u{200D}👧b");
        let mut cursor = Cursor::new(0, 1); // on the emoji
        let mut view = ViewState::new();

        handle_key_press(
            Key::Delete,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );
        assert_eq!(buffer.to_string(), "ab");
        assert_eq!(cursor.column, 1);
    }

    #[test]
    fn test_bengali_conjunct_single_arrow_press() {
        // ক্ষ = ক + ্ + ষ  (3 chars, 1 grapheme cluster)
        let mut buffer = create_test_buffer("ক্ষ");
        let mut cursor = Cursor::new(0, 0);
        let mut view = ViewState::new();

        handle_key_press(
            Key::ArrowRight,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );
        assert_eq!(
            cursor.column, 3,
            "single right-arrow should skip entire Bengali conjunct"
        );
    }

    #[test]
    fn test_bengali_conjunct_backspace() {
        let mut buffer = create_test_buffer("ক্ষ");
        let mut cursor = Cursor::new(0, 3);
        let mut view = ViewState::new();

        handle_key_press(
            Key::Backspace,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );
        assert_eq!(buffer.to_string(), "");
        assert_eq!(cursor.column, 0);
    }

    #[test]
    fn test_korean_jamo_single_arrow_press() {
        // Conjoining Hangul jamo: ᄒ + ᅡ + ᆫ = 3 chars, 1 grapheme
        let mut buffer = create_test_buffer("\u{1112}\u{1161}\u{11AB}");
        let mut cursor = Cursor::new(0, 0);
        let mut view = ViewState::new();

        handle_key_press(
            Key::ArrowRight,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );
        assert_eq!(cursor.column, 3, "should skip entire jamo syllable block");
    }

    #[test]
    fn test_combining_diacritic_arrow_right() {
        // e + combining acute = 2 chars, 1 grapheme
        let mut buffer = create_test_buffer("e\u{0301}x");
        let mut cursor = Cursor::new(0, 0);
        let mut view = ViewState::new();

        handle_key_press(
            Key::ArrowRight,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );
        assert_eq!(
            cursor.column, 2,
            "should skip base + combining mark as one grapheme"
        );
    }

    #[test]
    fn test_latin_unchanged_regression() {
        let mut buffer = create_test_buffer("Hello");
        let mut cursor = Cursor::new(0, 2);
        let mut view = ViewState::new();

        handle_key_press(
            Key::ArrowRight,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );
        assert_eq!(cursor.column, 3, "Latin should still move by 1");

        handle_key_press(
            Key::ArrowLeft,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );
        assert_eq!(cursor.column, 2, "Latin left should still move by 1");
    }

    #[test]
    fn test_backspace_latin_unchanged_regression() {
        let mut buffer = create_test_buffer("Hello");
        let mut cursor = Cursor::new(0, 5);
        let mut view = ViewState::new();

        handle_key_press(
            Key::Backspace,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );
        assert_eq!(buffer.to_string(), "Hell");
        assert_eq!(cursor.column, 4);
    }

    #[test]
    fn test_delete_at_end_of_line_joins() {
        let mut buffer = create_test_buffer("Hello\nWorld");
        let mut cursor = Cursor::new(0, 5);
        let mut view = ViewState::new();

        handle_key_press(
            Key::Delete,
            &Modifiers::NONE,
            &mut buffer,
            &mut cursor,
            &mut view,
        );
        assert_eq!(buffer.to_string(), "HelloWorld");
    }

    fn layout_wrapped(text: &str, wrap_width: f32) -> std::sync::Arc<egui::Galley> {
        let ctx = egui::Context::default();
        ctx.set_fonts(egui::FontDefinitions::default());
        let mut galley = None;
        let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
            galley = Some(ui.ctx().fonts_mut(|fonts| {
                fonts.layout(
                    text.to_owned(),
                    egui::FontId::monospace(14.0),
                    egui::Color32::WHITE,
                    wrap_width,
                )
            }));
        });
        galley.expect("wrapped galley")
    }

    fn wrap_width_after(prefix: &str) -> f32 {
        let ctx = egui::Context::default();
        ctx.set_fonts(egui::FontDefinitions::default());
        let mut width = 0.0;
        let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
            width = ui.ctx().fonts_mut(|fonts| {
                fonts
                    .layout_no_wrap(
                        prefix.to_owned(),
                        egui::FontId::monospace(14.0),
                        egui::Color32::WHITE,
                    )
                    .size()
                    .x
            }) + 1.0;
        });
        width
    }

    #[test]
    fn step_wrapped_down_from_left_edge_uses_the_next_row() {
        let galley = layout_wrapped("hi supercalifragilistic", wrap_width_after("hi "));
        assert!(
            galley.rows.len() >= 2,
            "fixture should wrap, rows={}",
            galley.rows.len()
        );
        let row1_start = galley.rows[0].glyphs.len();
        let goal_x = caret_x_in_galley(&galley, 0, false);
        let step = step_wrapped_vertical(&galley, 0, false, goal_x, false);

        match step {
            WrappedVerticalStep::SameLine(cursor) => {
                assert_eq!(cursor.column, row1_start);
                assert!(cursor.prefer_next_row);
                let painted = caret_x_in_galley(&galley, cursor.column, cursor.prefer_next_row);
                assert!(
                    painted < 2.0,
                    "caret should sit at the start of the next row, x={painted}"
                );
            }
            other => panic!("expected to stay on the line, got {other:?}"),
        }
    }

    #[test]
    fn step_wrapped_down_then_up_restores_the_column() {
        let galley = layout_wrapped("hi supercalifragilistic", wrap_width_after("hi "));
        let column = 1;
        assert!(galley.rows[0].glyphs.len() > column);
        let goal_x = caret_x_in_galley(&galley, column, false);
        let down = step_wrapped_vertical(&galley, column, false, goal_x, false);
        let WrappedVerticalStep::SameLine(landed) = down else {
            panic!("down should stay on the wrapped line, got {down:?}");
        };
        assert_ne!(landed.column, column);

        let up =
            step_wrapped_vertical(&galley, landed.column, landed.prefer_next_row, goal_x, true);
        match up {
            WrappedVerticalStep::SameLine(cursor) => assert_eq!(cursor.column, column),
            other => panic!("up should return to column {column}, got {other:?}"),
        }
    }
}
