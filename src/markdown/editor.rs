//! WYSIWYG Markdown Editor Widget
//!
//! This module provides a WYSIWYG (What You See Is What You Get) markdown editor
//! that renders markdown as editable egui widgets, allowing users to edit content
//! directly in rendered view.
//!
//! # Features
//! - Parses markdown into AST using the parser from Task 19
//! - Renders each AST node as an editable egui widget
//! - Propagates edits back to markdown source
//! - Supports toggling between raw and rendered modes
//! - Theme-aware styling
//! - Word processor-like keyboard interactions (Enter, Backspace, Tab, Shift+Tab)
//!
//! # Keyboard Interactions (WYSIWYG Mode)
//! - **Enter in Paragraph**: Splits the paragraph at cursor into two paragraphs
//! - **Enter in List Item**: Splits the list item, inserting a new item after
//! - **Enter on Empty List Item**: Exits the list, creates a paragraph after
//! - **Enter in Heading**: Creates a new paragraph below the heading
//! - **Backspace at List Item Start**: Merges with previous item or converts to paragraph
//! - **Tab in List Item**: Indents to create nested list
//! - **Shift+Tab in Nested List**: Outdents to parent level
//!
//! # Example
//! ```ignore
//! let output = MarkdownEditor::new(&mut content)
//!     .with_settings(&settings)
//!     .show(ui);
//!
//! if output.changed {
//!     // Content was modified
//! }
//! ```

// Allow dead code and unused imports - this module has builder pattern methods and output fields for future extensibility
// The ast_ops imports are for planned WYSIWYG keyboard interactions (Enter, Backspace, Tab behavior)
// - too_many_arguments: Rendering functions need many parameters for proper configuration
// - only_used_in_recursion: Recursive rendering functions pass context through
// - ptr_arg: Using &mut String for direct source modification
// - needless_range_loop: Index loops are clearer for line-by-line source manipulation
#![allow(dead_code)]
#![allow(unused_imports)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::only_used_in_recursion)]
#![allow(clippy::ptr_arg)]
#![allow(clippy::needless_range_loop)]

use crate::config::{EditorFont, HeaderSpacing, MaxLineWidth, ParagraphIndent, Settings, Theme};
use crate::fonts;
use crate::markdown::ast_ops::{
    exit_list_to_paragraph, heading_enter, indent_list_item, merge_with_previous_list_item,
    outdent_list_item, split_list_item, split_paragraph, EditContext, EditNodeType, StructuralEdit,
};
use crate::markdown::cache;
use crate::markdown::code_execution::CodeExecutionUi;
use crate::markdown::parser::{
    parse_markdown, CalloutType, HeadingLevel, ListType, MarkdownDocument, MarkdownNode,
    MarkdownNodeType, TableAlignment,
};
use crate::markdown::rendered_arrow_nav::{
    self, adjacent_navigable, collect_navigable_blocks, scroll_y_for_source_line, ArrowNavDir,
};
use crate::markdown::rendered_commit_undo;
use crate::markdown::rendered_session::{
    self, BlockRef, CommitPolicy, PendingActivation, RenderedEditSession,
};
use crate::markdown::video_embed::rewrite_video_embed_dimensions;
use crate::markdown::video_render::{self, VideoEmbedResizeContext, VideoRenderColors};
use crate::markdown::widgets::{
    formatted_link_hits_id, pointer_over_screen_link, take_open_link_click, CodeBlockData,
    EditableCodeBlock, EditableTable, MermaidBlock, MermaidBlockData, RenderedLinkState,
    RenderedLinkWidget, TableData, TableEditState, WidgetColors,
};
use crate::path_utils::resolve_local_image_path;
use crate::state::LineEnding;
use crate::ui::{
    parse_frontmatter_fields, render_nav_buttons, FrontmatterField, FrontmatterValue,
    MermaidPopupState, NavAction,
};
use eframe::egui::{
    self, Color32, ColorImage, FontId, Key, Margin, Response, RichText, ScrollArea, Stroke,
    TextEdit, TextureHandle, TextureOptions, Ui, Vec2,
};
use log::{debug, warn};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
// Editor Mode
// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

/// The editing mode for the markdown editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditorMode {
    /// Raw markdown text editing mode
    #[default]
    Raw,
    /// WYSIWYG rendered editing mode
    Rendered,
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
// Editor Output
// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

/// Result of showing the markdown editor widget.
pub struct MarkdownEditorOutput {
    /// The egui response from the editor container.
    pub response: Response,
    /// Whether the content was modified.
    pub changed: bool,
    /// True when block-commit undo entries were queued this frame (see `rendered_commit_undo`).
    pub undo_recorded: bool,
    /// Caret position as source (line, column), 0-indexed.
    ///
    /// `None` in Rendered mode when no block holds a text caret (nothing in edit,
    /// or the caret is in a table cell / code block); callers keep their last value.
    pub cursor_position: Option<(usize, usize)>,
    /// Current editing mode.
    pub mode: EditorMode,
    /// Focused element info for rendered mode (character range in source)
    pub focused_element: Option<FocusedElement>,
    /// Current scroll offset (for sync scrolling)
    pub scroll_offset: f32,
    /// Total content height inside the scroll area (for sync scrolling)
    pub content_height: f32,
    /// Viewport height of the scroll area (for sync scrolling)
    pub viewport_height: f32,
    /// Line-to-Y mappings for rendered mode (source_line -> rendered_y)
    /// Used for accurate scroll sync between Raw and Rendered modes
    pub line_mappings: Vec<LineMapping>,
    /// Wikilink target that was clicked (for navigation).
    /// When set, the caller should resolve this target to a file path and open it.
    pub wikilink_clicked: Option<String>,
}

/// Maps a source line range to a rendered Y position range.
/// Used for scroll synchronization between Raw and Rendered views.
#[derive(Debug, Clone, Default)]
pub struct LineMapping {
    /// Start line in source (1-indexed)
    pub start_line: usize,
    /// End line in source (1-indexed)  
    pub end_line: usize,
    /// Y position where this element starts in rendered view
    pub rendered_y: f32,
    /// Height of this element in rendered view (pixels)
    pub rendered_height: f32,
}

// â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
// Viewport Culling
// â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

/// Extra pixels above and below the viewport to pre-render, avoiding pop-in
/// during fast scrolling.
const VIEWPORT_OVERSCAN_PX: f32 = 500.0;

/// Spacing between rendered blocks (must match the `item_spacing.y` set during layout).
const BLOCK_ITEM_SPACING_Y: f32 = 1.0;

/// Extra vertical space after block-level paragraphs (and code blocks) so consecutive
/// paragraphs are visibly separated; ~0.5em at 32px line height. Included in viewport
/// block height measurements via `render_node` layout (not added to `BLOCK_ITEM_SPACING_Y`).
const PARAGRAPH_TRAILING_SPACE_Y: f32 = 16.0;

/// Max blocks to newly measure (via full egui render) per frame during the
/// progressive measurement pass.  Keeps first-frame cost bounded for large
/// documents (10K+ blocks) while the scroll position self-corrects.
const MAX_NEW_MEASUREMENTS_PER_FRAME: usize = 20;

/// Baseline pixels-per-line used for heuristic height estimates when a block
/// has never been rendered.  Roughly matches a 14 px body font with default
/// line spacing.
const ESTIMATED_LINE_HEIGHT_PX: f32 = 20.0;

/// Cached block positions for the rendered view, stored in egui temp memory.
/// Invalidated when content or available width changes.
#[derive(Clone)]
struct ViewportCullingState {
    content_hash: u64,
    available_width: f32,
    /// Y offset where each block starts (includes inter-block spacing).
    block_start_y: Vec<f32>,
    /// Rendered height of each top-level block (excludes `BLOCK_ITEM_SPACING_Y` between
    /// blocks; includes in-flow spacing such as [`PARAGRAPH_TRAILING_SPACE_Y`] after
    /// paragraphs and code blocks).
    block_heights: Vec<f32>,
    /// Total content height (blocks + spacing), measured from the layout.
    total_height: f32,
    /// Per-block flag: `true` = height was obtained from a real egui render or
    /// the block-height cache; `false` = heuristic estimate only.
    block_measured: Vec<bool>,
    /// `(start_line, end_line)` per top-level block — used to reuse layout when only
    /// inline content changes (e.g. task checkbox toggles) without remeasuring.
    block_line_ranges: Vec<(usize, usize)>,
}

fn block_line_ranges_from_nodes(children: &[MarkdownNode]) -> Vec<(usize, usize)> {
    children
        .iter()
        .map(|n| (n.start_line, n.end_line))
        .collect()
}

fn block_structure_matches(ranges: &[(usize, usize)], children: &[MarkdownNode]) -> bool {
    !ranges.is_empty()
        && ranges.len() == children.len()
        && ranges
            .iter()
            .zip(children.iter())
            .all(|(&(s, e), n)| n.start_line == s && n.end_line == e)
}

/// True when the user is actively scrolling (wheel or scrollbar drag), not merely clicking.
fn is_active_scroll_input(ui: &Ui) -> bool {
    ui.input(|i| {
        i.smooth_scroll_delta.y.abs() > 0.5
            || (i.pointer.any_down() && i.pointer.is_decidedly_dragging())
    })
}

// â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
// Block Source Extraction (for per-block height caching)
// â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

/// Byte offset of the start of each line.
/// `offsets[0]` = byte start of line 1, `offsets[1]` = byte start of line 2, etc.
fn line_start_byte_offsets(content: &str) -> Vec<usize> {
    let mut offsets = vec![0];
    for (i, &b) in content.as_bytes().iter().enumerate() {
        if b == b'\n' {
            offsets.push(i + 1);
        }
    }
    offsets
}

/// Extract the source text for a block spanning `start_line..=end_line` (1-indexed).
fn block_source_slice<'a>(
    content: &'a str,
    offsets: &[usize],
    start_line: usize,
    end_line: usize,
) -> &'a str {
    if start_line == 0 || end_line == 0 || offsets.is_empty() {
        return "";
    }
    let start = offsets
        .get(start_line.saturating_sub(1))
        .copied()
        .unwrap_or(0);
    let end = offsets.get(end_line).copied().unwrap_or(content.len());
    &content[start..end.min(content.len())]
}

/// Heuristic height for a block that has never been rendered.
/// Uses `(end_line - start_line + 1) * ESTIMATED_LINE_HEIGHT_PX` as baseline,
/// with a small per-block minimum to avoid zero-height placeholders.
fn estimate_block_height(start_line: usize, end_line: usize) -> f32 {
    let lines = if end_line >= start_line {
        (end_line - start_line + 1) as f32
    } else {
        1.0
    };
    (lines * ESTIMATED_LINE_HEIGHT_PX).max(ESTIMATED_LINE_HEIGHT_PX)
}

// â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
// Rendered View Search Highlight Overlay
// â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

/// Converts a byte position in the source to a 1-indexed line number.
fn byte_pos_to_line_1indexed(line_offsets: &[usize], byte_pos: usize) -> usize {
    match line_offsets.binary_search(&byte_pos) {
        Ok(idx) => idx + 1,
        Err(idx) => idx, // idx is the line whose start is > byte_pos, so line = idx
    }
}

/// Convert a source byte offset to a 1-indexed line number.
///
/// Used by Find (#175) to map the current match into a `scroll_to_line` target
/// for the rendered / split preview viewport.
pub fn source_byte_to_line_1indexed(content: &str, byte_pos: usize) -> usize {
    let offsets = line_start_byte_offsets(content);
    if offsets.is_empty() {
        return 1;
    }
    byte_pos_to_line_1indexed(&offsets, byte_pos.min(content.len()))
}

/// Resolve the 1-indexed source line for the current search match, if any.
pub fn search_match_source_line(
    content: &str,
    matches: &[(usize, usize)],
    current_match: usize,
) -> Option<usize> {
    matches
        .get(current_match)
        .map(|(start, _)| source_byte_to_line_1indexed(content, *start))
}

/// Paints search highlight overlays for matches that fall within a rendered block.
///
/// For table blocks, highlights are subdivided into per-row strips.
/// For other blocks (paragraphs, headings), a full-width strip is painted.
#[allow(clippy::too_many_arguments)]
fn paint_rendered_search_highlights(
    ui: &Ui,
    search_highlights: &[(usize, usize)],
    current_match: usize,
    content: &str,
    line_offsets: &[usize],
    node_start_line: usize,
    node_end_line: usize,
    block_y_top: f32,
    block_y_bottom: f32,
    block_left: f32,
    block_right: f32,
    is_table: bool,
    is_dark: bool,
) {
    if search_highlights.is_empty() || node_start_line == 0 {
        return;
    }

    let block_start_byte = line_offsets
        .get(node_start_line.saturating_sub(1))
        .copied()
        .unwrap_or(0);
    let block_end_byte = line_offsets
        .get(node_end_line)
        .copied()
        .unwrap_or(content.len());

    let current_match_color = if is_dark {
        Color32::from_rgba_unmultiplied(255, 200, 0, 100)
    } else {
        Color32::from_rgba_unmultiplied(255, 220, 0, 120)
    };
    let other_match_color = if is_dark {
        Color32::from_rgba_unmultiplied(180, 150, 50, 60)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 100, 80)
    };

    let block_height = block_y_bottom - block_y_top;
    let total_source_lines = node_end_line.saturating_sub(node_start_line) + 1;
    if block_height <= 0.0 || total_source_lines == 0 {
        return;
    }

    let painter = ui.painter();

    for (idx, &(match_start, match_end)) in search_highlights.iter().enumerate() {
        if match_end <= block_start_byte || match_start >= block_end_byte {
            continue;
        }

        let color = if idx == current_match {
            current_match_color
        } else {
            other_match_color
        };

        let match_line = byte_pos_to_line_1indexed(line_offsets, match_start);

        if is_table {
            // Table: subdivide into rows. Each source line = one visual row,
            // except the separator line (start_line + 1) is collapsed.
            let table_lines = total_source_lines;
            let visual_rows = if table_lines > 2 {
                table_lines - 1 // header + data rows (separator merged)
            } else {
                table_lines.max(1)
            };
            let row_height = block_height / visual_rows as f32;

            let offset_from_start = match_line.saturating_sub(node_start_line);
            let visual_row = if offset_from_start == 0 {
                0 // header
            } else if offset_from_start == 1 {
                continue; // separator line â€” skip
            } else {
                offset_from_start - 1 // data rows shifted by 1 (separator removed)
            };

            let row_y = block_y_top + visual_row as f32 * row_height;
            let highlight_rect = egui::Rect::from_min_max(
                egui::Pos2::new(block_left, row_y),
                egui::Pos2::new(block_right, row_y + row_height),
            );
            painter.rect_filled(highlight_rect, 2.0, color);
        } else {
            // Non-table block: paint a proportional strip
            let line_frac =
                (match_line.saturating_sub(node_start_line)) as f32 / total_source_lines as f32;
            let approx_line_height = block_height / total_source_lines as f32;
            let y = block_y_top + line_frac * block_height;
            let highlight_rect = egui::Rect::from_min_max(
                egui::Pos2::new(block_left, y),
                egui::Pos2::new(block_right, (y + approx_line_height).min(block_y_bottom)),
            );
            painter.rect_filled(highlight_rect, 2.0, color);
        }
    }
}

/// Information about the currently focused element in rendered mode.
#[derive(Debug, Clone)]
pub struct FocusedElement {
    /// Start character index in source markdown
    pub start_char: usize,
    /// End character index in source markdown
    pub end_char: usize,
    /// Selection within the element (relative to element start)
    pub selection: Option<(usize, usize)>,
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
// Theme Colors
// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

/// Theme-aware colors for the WYSIWYG editor.
#[derive(Debug, Clone)]
pub struct EditorColors {
    /// Background color
    pub background: Color32,
    /// Primary text color
    pub text: Color32,
    /// Heading text color
    pub heading: Color32,
    /// Code background color
    pub code_bg: Color32,
    /// Code text color
    pub code_text: Color32,
    /// Block quote border color
    pub quote_border: Color32,
    /// Block quote text color
    pub quote_text: Color32,
    /// Link color
    pub link: Color32,
    /// Horizontal rule color
    pub hr: Color32,
    /// List bullet/number color
    pub list_marker: Color32,
    /// Task list checkbox color
    pub checkbox: Color32,
}

impl EditorColors {
    /// Create colors for the given theme and user accent. Hyperlink color stays standard blue.
    pub fn from_theme(theme: Theme, visuals: &egui::Visuals, accent: Color32) -> Self {
        let mut c = match theme {
            Theme::Dark => Self::dark(),
            Theme::Light => Self::light(),
            Theme::System => {
                if visuals.dark_mode {
                    Self::dark()
                } else {
                    Self::light()
                }
            }
        };
        let dark = match theme {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::System => visuals.dark_mode,
        };
        c.heading = accent;
        c.checkbox = accent;
        c.link = crate::theme::accent::standard_link_color(dark);
        c
    }

    /// Dark theme colors (default accent/link before `from_theme` overrides).
    pub fn dark() -> Self {
        Self {
            background: Color32::from_rgb(30, 30, 30),
            text: Color32::from_rgb(220, 220, 220),
            heading: Color32::from_rgb(100, 180, 255),
            code_bg: Color32::from_rgb(45, 45, 45),
            code_text: Color32::from_rgb(200, 200, 150),
            quote_border: Color32::from_rgb(80, 80, 80),
            quote_text: Color32::from_rgb(180, 180, 180),
            link: Color32::from_rgb(100, 180, 255),
            hr: Color32::from_rgb(80, 80, 80),
            list_marker: Color32::from_rgb(150, 150, 150),
            checkbox: Color32::from_rgb(100, 180, 255),
        }
    }

    /// Light theme colors.
    pub fn light() -> Self {
        Self {
            background: Color32::from_rgb(255, 255, 255),
            text: Color32::from_rgb(30, 30, 30),
            heading: Color32::from_rgb(0, 100, 180),
            code_bg: Color32::from_rgb(245, 245, 245),
            code_text: Color32::from_rgb(80, 80, 80),
            quote_border: Color32::from_rgb(200, 200, 200),
            quote_text: Color32::from_rgb(100, 100, 100),
            link: Color32::from_rgb(0, 100, 180),
            hr: Color32::from_rgb(200, 200, 200),
            list_marker: Color32::from_rgb(100, 100, 100),
            checkbox: Color32::from_rgb(0, 100, 180),
        }
    }
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
// Editable Node State
// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

/// State for an editable node in the WYSIWYG editor.
/// This tracks the text content and modification status of each editable element.
#[derive(Debug, Clone)]
struct EditableNode {
    /// Unique ID for this node
    id: usize,
    /// The text content being edited
    text: String,
    /// Start line in source (for mapping back)
    start_line: usize,
    /// End line in source (for mapping back)
    end_line: usize,
    /// Whether this node was modified
    modified: bool,
}

/// Tracks all editable nodes and their states.
#[derive(Debug, Clone, Default)]
struct EditState {
    /// All editable nodes indexed by their ID
    nodes: Vec<EditableNode>,
    /// Counter for generating unique node IDs
    next_id: usize,
    /// Currently focused node ID
    focused_node: Option<usize>,
    /// Selection within the focused node (start, end) - relative to node text
    focused_selection: Option<(usize, usize)>,
}

impl EditState {
    fn new() -> Self {
        Self::default()
    }

    fn add_node(&mut self, text: String, start_line: usize, end_line: usize) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.nodes.push(EditableNode {
            id,
            text,
            start_line,
            end_line,
            modified: false,
        });
        id
    }

    fn get_node_mut(&mut self, id: usize) -> Option<&mut EditableNode> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }

    fn any_modified(&self) -> bool {
        self.nodes.iter().any(|n| n.modified)
    }

    fn clear(&mut self) {
        self.nodes.clear();
        self.next_id = 0;
        self.focused_node = None;
        self.focused_selection = None;
    }

    /// Set the currently focused node and selection within it
    fn set_focus(&mut self, node_id: usize, selection: Option<(usize, usize)>) {
        self.focused_node = Some(node_id);
        self.focused_selection = selection;
    }

    /// Get focused element info for the output
    fn get_focused_element(&self, source: &str) -> Option<FocusedElement> {
        let node_id = self.focused_node?;
        let node = self.nodes.iter().find(|n| n.id == node_id)?;

        // Convert line numbers to character indices
        let start_char = line_to_char_index(source, node.start_line);
        let end_char = line_to_char_index(source, node.end_line + 1).min(source.len());

        Some(FocusedElement {
            start_char,
            end_char,
            selection: self.focused_selection,
        })
    }
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
// Structural Edit State
// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

/// Tracks the context of the currently focused editable widget for structural operations.
/// This enables word processor-like keyboard behavior (Enter, Backspace, Tab).
#[derive(Debug, Clone, Default)]
struct StructuralEditState {
    /// Pending structural edit to apply at end of frame
    pending_edit: Option<StructuralEdit>,
    /// Current edit context (populated when a widget is focused)
    current_context: Option<EditContext>,
}

impl StructuralEditState {
    fn new() -> Self {
        Self::default()
    }

    /// Set the current edit context (called when a widget gains focus or is edited)
    fn set_context(&mut self, ctx: EditContext) {
        self.current_context = Some(ctx);
    }

    /// Clear the current context
    fn clear_context(&mut self) {
        self.current_context = None;
    }

    /// Set a pending structural edit to apply
    fn set_pending_edit(&mut self, edit: StructuralEdit) {
        if edit.performed {
            self.pending_edit = Some(edit);
        }
    }

    /// Take the pending edit (returns and clears it)
    fn take_pending_edit(&mut self) -> Option<StructuralEdit> {
        self.pending_edit.take()
    }
}

/// Result of checking for structural key presses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StructuralKeyAction {
    /// No structural key was pressed
    None,
    /// Enter key pressed
    Enter,
    /// Backspace at position 0
    BackspaceAtStart,
    /// Tab key pressed
    Tab,
    /// Shift+Tab pressed
    ShiftTab,
}

/// Check if a structural key was pressed given the input state.
fn check_structural_keys(ui: &Ui, cursor_at_start: bool) -> StructuralKeyAction {
    ui.input(|i| {
        // Check Enter (without modifiers to avoid conflicts with Shift+Enter for line break)
        if i.key_pressed(Key::Enter) && !i.modifiers.shift && !i.modifiers.ctrl && !i.modifiers.alt
        {
            return StructuralKeyAction::Enter;
        }

        // Check Backspace at start of text
        if i.key_pressed(Key::Backspace) && cursor_at_start {
            return StructuralKeyAction::BackspaceAtStart;
        }

        // Check Tab (without Shift)
        if i.key_pressed(Key::Tab) && !i.modifiers.shift {
            return StructuralKeyAction::Tab;
        }

        // Check Shift+Tab
        if i.key_pressed(Key::Tab) && i.modifiers.shift {
            return StructuralKeyAction::ShiftTab;
        }

        StructuralKeyAction::None
    })
}

// ── Rendered arrow navigation (#170) ─────────────────────────────────────────

/// Process-global: navigable BlockRef list for the rendered editor this frame.
fn arrow_nav_blocks_key() -> egui::Id {
    egui::Id::new("ferrite_rendered_arrow_nav_blocks")
}

/// Process-global: pending Up/Down leave from a focused block TextEdit.
fn arrow_nav_pending_key() -> egui::Id {
    egui::Id::new("ferrite_rendered_arrow_nav_pending")
}

/// Last navigable block for container Up/Down (preview lock + post-Enter continuity).
/// Scoped per rendered editor so Split/multi-tab sessions do not cross-pollinate.
fn arrow_nav_sel_key(ui: &Ui) -> egui::Id {
    ui.memory(|m| {
        m.data
            .get_temp::<egui::Id>(egui::Id::new("ferrite.rendered_editor_id"))
            .unwrap_or_else(|| ui.id())
    })
    .with("ferrite_rendered_arrow_nav_sel")
}

/// Per-widget cache of `(row_count, cursor_row)` from the previous TextEdit paint.
fn arrow_nav_row_cache_id(widget_id: egui::Id) -> egui::Id {
    widget_id.with("arrow_nav_row_cache")
}

fn remember_arrow_nav_sel(ui: &Ui, block: BlockRef) {
    if matches!(block, BlockRef::TableCell { .. }) {
        return;
    }
    // Compute the key *before* taking the write lock: `arrow_nav_sel_key` reads
    // egui memory, and egui's context lock is not re-entrant. Calling it inside
    // `memory_mut` self-deadlocked the UI thread (QA ISS-1).
    let key = arrow_nav_sel_key(ui);
    ui.memory_mut(|m| {
        m.data.insert_temp(key, block);
    });
}

/// After leaving click-to-edit, keep keyboard ownership on the block's display sense
/// so Up/Down can continue without requiring the pointer to stay over the preview.
fn handoff_arrow_nav_after_edit_exit(ui: &Ui, block: BlockRef) {
    remember_arrow_nav_sel(ui, block);
    let sense_id = block.widget_id(ui).with("display_sense");
    ui.memory_mut(|m| m.request_focus(sense_id));
}

fn consume_vertical_arrow(ui: &Ui, dir: ArrowNavDir) {
    ui.input_mut(|i| {
        let key = match dir {
            ArrowNavDir::Up => Key::ArrowUp,
            ArrowNavDir::Down => Key::ArrowDown,
        };
        let _ = i.consume_key(egui::Modifiers::NONE, key);
        i.events.retain(|e| {
            !matches!(
                e,
                egui::Event::Key {
                    key: k,
                    pressed: true,
                    modifiers,
                    ..
                } if *k == key && !modifiers.any()
            )
        });
    });
}

/// If the focused widget is at a visual-row boundary and ArrowUp/Down was pressed,
/// consume the key and queue a block-to-block move.
fn queue_boundary_arrow_nav_if_needed(ui: &Ui, widget_id: egui::Id, text_char_len: usize) -> bool {
    // Preview lock: there is no caret; Up/Down scroll the preview instead
    // (`take_locked_preview_arrow_presses`).
    if crate::markdown::preview_locked_from_ui(ui) {
        return false;
    }

    let focused = ui.ctx().memory(|m| m.focused() == Some(widget_id));
    if !focused {
        return false;
    }

    let dir = ui.input(|i| {
        if i.modifiers.any() {
            return None;
        }
        if i.key_pressed(Key::ArrowUp) {
            Some(ArrowNavDir::Up)
        } else if i.key_pressed(Key::ArrowDown) {
            Some(ArrowNavDir::Down)
        } else {
            None
        }
    });
    let Some(dir) = dir else {
        return false;
    };

    let cursor_index = egui::text_edit::TextEditState::load(ui.ctx(), widget_id)
        .and_then(|s| s.cursor.char_range())
        .map(|r| r.primary.index)
        .unwrap_or(0);

    let leave = if let Some((n_rows, row)) = ui.memory(|m| {
        m.data
            .get_temp::<(usize, usize)>(arrow_nav_row_cache_id(widget_id))
    }) {
        match dir {
            ArrowNavDir::Up => row == 0,
            ArrowNavDir::Down => row + 1 >= n_rows.max(1),
        }
    } else {
        rendered_arrow_nav::should_leave_block_on_arrow_char_fallback(
            text_char_len,
            cursor_index,
            dir,
        )
    };

    if !leave {
        return false;
    }

    consume_vertical_arrow(ui, dir);
    ui.memory_mut(|m| {
        m.data.insert_temp(arrow_nav_pending_key(), dir);
    });
    true
}

fn store_arrow_nav_row_cache(
    ui: &Ui,
    widget_id: egui::Id,
    galley: &egui::Galley,
    cursor_index: usize,
) {
    let n_rows = galley.rows.len().max(1);
    let row = if galley.rows.is_empty() {
        0
    } else {
        galley
            .layout_from_cursor(egui::text::CCursor::new(cursor_index))
            .row
    };
    ui.memory_mut(|m| {
        m.data
            .insert_temp(arrow_nav_row_cache_id(widget_id), (n_rows, row));
    });
}

fn heading_seed_fallback(source: &str, line: usize) -> String {
    source
        .lines()
        .nth(line.saturating_sub(1))
        .map(|l| {
            let (_, content) = split_container_prefix(l);
            crate::markdown::parser::strip_github_inline_html_plain(
                &content.trim_start_matches('#').trim(),
            )
        })
        .unwrap_or_default()
}

fn seed_session_block_text(
    session: &mut RenderedEditSession,
    block: BlockRef,
    source: &str,
    edit_state: &EditState,
) {
    if session.blocks.contains_key(&block) {
        return;
    }
    // Seed from the parsed AST node so the text matches what the render and
    // commit paths use (`seed_edit_state_for_active_block`). Raw-line
    // heuristics here previously truncated multi-line paragraphs whose end
    // line was missing from the viewport-culled `edit_state` and mis-seeded
    // headings (blockquoted, closing hashes, literal `#` text); a later commit
    // from that seed replaced the block's full span with the truncated text.
    let node_span = cache::get_or_parse(source).ok().and_then(|doc| {
        find_block_node_for_ref(&doc.root, block, block_start_line(block))
            .map(|n| (n.text_content(), n.start_line, n.end_line))
    });

    let text = match block {
        BlockRef::Heading { line, .. } => {
            if let Ok(doc) = cache::get_or_parse(source) {
                if let Some(n) = find_block_node_for_ref(&doc.root, block, line) {
                    crate::markdown::parser::heading_plain_text(n)
                } else {
                    heading_seed_fallback(source, line)
                }
            } else {
                heading_seed_fallback(source, line)
            }
        }
        BlockRef::Paragraph { line } | BlockRef::FormattedParagraph { line, .. } => {
            let (start, end) = match &node_span {
                Some((_, start, end)) => (*start, *end),
                None => {
                    let end = edit_state
                        .nodes
                        .iter()
                        .find(|n| n.start_line == line)
                        .map(|n| n.end_line)
                        .unwrap_or(line);
                    (line, end)
                }
            };
            extract_paragraph_content(source, start, end)
        }
        BlockRef::ListItem { line, .. } | BlockRef::FormattedListItem { line, .. } => {
            let end = list_item_paragraph_end_line(source, block, line);
            extract_list_item_content(source, line, end)
        }
        BlockRef::TableCell { .. } | BlockRef::CodeBlock { .. } => return,
    };
    session.seed_block_text(block, text);
}

/// True when `focused` is a rendered-preview display-sense id for the active or
/// last-navigated block. Raw/find/command-palette ids return false so Split raw
/// keeps ArrowUp/Down even if the pointer rests over the preview.
fn is_rendered_display_nav_focus(
    session: &RenderedEditSession,
    ui: &Ui,
    focused: egui::Id,
) -> bool {
    let last = ui.memory(|m| m.data.get_temp::<BlockRef>(arrow_nav_sel_key(ui)));
    for block in session.active.into_iter().chain(last) {
        if focused == block.widget_id(ui).with("display_sense") {
            return true;
        }
    }
    false
}

/// Lines (multiples of the font size) scrolled per ArrowUp/Down press in a locked preview.
const LOCKED_PREVIEW_ARROW_SCROLL_LINES: f32 = 3.0;

/// Net ArrowDown presses (negative = ArrowUp) a locked preview should scroll by.
///
/// A locked preview is read-only and shows no caret, so Up/Down scroll the view
/// rather than move an invisible block cursor (QA ISS-76). Consumes the keys it
/// takes. Split-safe like block navigation: nothing is taken while another widget
/// (Raw editor, Find, a dialog) has keyboard focus or the pointer is over another pane.
fn take_locked_preview_arrow_presses(
    ui: &Ui,
    session: &RenderedEditSession,
    preview_rect: egui::Rect,
) -> i32 {
    let pointer_pos = ui.input(|i| i.pointer.interact_pos());
    if pointer_pos.is_some_and(|p| !preview_rect.contains(p)) {
        return 0;
    }
    let preview_owns_focus = match ui.ctx().memory(|m| m.focused()) {
        None => true,
        // Focus left on a block's display sense from before the lock was turned on.
        Some(focused) => is_rendered_display_nav_focus(session, ui, focused),
    };
    if !preview_owns_focus {
        return 0;
    }

    ui.input_mut(|i| {
        if i.modifiers.any() {
            return 0;
        }
        let down = i.count_and_consume_key(egui::Modifiers::NONE, Key::ArrowDown);
        let up = i.count_and_consume_key(egui::Modifiers::NONE, Key::ArrowUp);
        down as i32 - up as i32
    })
}

/// Scroll offset after `net_presses_down` arrow presses of `step` pixels each, or
/// `None` when the view would not move (no press, or already at that edge).
fn locked_preview_arrow_scroll_target(
    current_offset: f32,
    net_presses_down: i32,
    step: f32,
    max_offset: f32,
) -> Option<f32> {
    let target = (current_offset + net_presses_down as f32 * step).clamp(0.0, max_offset.max(0.0));
    ((target - current_offset).abs() > 0.5).then_some(target)
}

/// Scroll offset that brings an arrow-nav target block into view, or `None` to stay put.
///
/// `block_top..block_bottom` and `viewport` are in scroll-content coordinates.
/// A block that already shows at least [`ARROW_NAV_MIN_VISIBLE_PX`] is left where it
/// is; otherwise its top goes near the top of the view. The offset is clamped to the
/// real scroll range: egui draws one frame at an out-of-range offset before clamping,
/// so the old unconditional `top - 8` jumped the page on every Up/Down in a short
/// document (content above the target vanished for a frame, then snapped back).
fn arrow_nav_scroll_offset(
    block_top: f32,
    block_bottom: f32,
    viewport: egui::Rect,
    total_height: f32,
) -> Option<f32> {
    let visible_px = block_bottom.min(viewport.max.y) - block_top.max(viewport.min.y);
    let needed = (block_bottom - block_top).min(ARROW_NAV_MIN_VISIBLE_PX);
    if visible_px >= needed {
        return None;
    }
    let max_offset = (total_height - viewport.height()).max(0.0);
    let target = (block_top - 8.0).clamp(0.0, max_offset);
    ((target - viewport.min.y).abs() > 0.5).then_some(target)
}

/// How much of a block must show for arrow navigation to leave the scroll alone.
const ARROW_NAV_MIN_VISIBLE_PX: f32 = 24.0;

/// Pending reveal of the last arrow move's target, scoped to one rendered editor
/// (`nav_scroll_id` derives from the per-tab editor id), so a tab switch on the
/// next pass cannot make another document consume it, and to its `source_epoch`,
/// so a reload or external change drops it with the widget ids it names.
fn arrow_nav_reveal_key(nav_scroll_id: egui::Id, source_epoch: u64) -> egui::Id {
    nav_scroll_id.with("arrow_nav_reveal").with(source_epoch)
}

/// Drop a pending arrow-move reveal: an explicit scroll (Ctrl+Home/End, the nav
/// buttons, the mouse wheel) wins over it, or it would scroll back next pass.
fn cancel_arrow_nav_reveal(ui: &Ui, nav_scroll_id: egui::Id, source_epoch: u64) {
    let key = arrow_nav_reveal_key(nav_scroll_id, source_epoch);
    ui.memory_mut(|m| m.data.remove::<ArrowNavReveal>(key));
}

/// Passes after an arrow move during which its target may still be revealed.
const ARROW_NAV_REVEAL_PASSES: u64 = 5;

/// A pending arrow-move reveal: the target's editor id, the pass of the move, and
/// whether the move went down (caret on the first row) or up (caret on the last).
type ArrowNavReveal = (egui::Id, u64, bool);

/// The part of the target's editor that holds the caret after an arrow move: its
/// first row after ArrowDown, its last row after ArrowUp (one row is about
/// [`ARROW_NAV_MIN_VISIBLE_PX`] tall). Revealing the whole editor would do nothing
/// for a block taller than the viewport that already spans both of its edges.
fn arrow_nav_reveal_rect(editor_rect: egui::Rect, moved_down: bool) -> egui::Rect {
    let h = editor_rect.height().min(ARROW_NAV_MIN_VISIBLE_PX);
    if moved_down {
        egui::Rect::from_min_size(editor_rect.min, egui::vec2(editor_rect.width(), h))
    } else {
        egui::Rect::from_min_max(
            egui::pos2(editor_rect.min.x, editor_rect.max.y - h),
            editor_rect.max,
        )
    }
}

/// Scroll the caret row of the block activated by the last arrow move into view,
/// once its editor is drawn.
///
/// Uses the widget's real rect, so a list item deep inside a long list is shown
/// even when its list is already partly visible. `scroll_to_rect` with no align
/// moves only as far as needed and not at all when the rect is visible, so this
/// never makes the view jump (#224).
fn reveal_arrow_nav_target(ui: &mut Ui, nav_scroll_id: egui::Id, source_epoch: u64) {
    let key = arrow_nav_reveal_key(nav_scroll_id, source_epoch);
    let Some((id, set_at, moved_down)) = ui.memory(|m| m.data.get_temp::<ArrowNavReveal>(key))
    else {
        return;
    };
    let pass = ui.ctx().cumulative_pass_nr();
    if pass <= set_at {
        return; // the move happened this pass: the editor is not drawn yet
    }
    // A block-level scroll is still pending: its rect would be stale.
    if ui.memory(|m| m.data.get_temp::<f32>(nav_scroll_id).is_some()) {
        return;
    }
    let rect = ui.ctx().read_response(id).map(|r| r.rect);
    if rect.is_some() || pass > set_at + ARROW_NAV_REVEAL_PASSES {
        ui.memory_mut(|m| m.data.remove::<ArrowNavReveal>(key));
    }
    if let Some(rect) = rect {
        ui.scroll_to_rect(arrow_nav_reveal_rect(rect, moved_down), None);
    }
}

fn apply_pending_arrow_navigation(
    ui: &mut Ui,
    session: &mut RenderedEditSession,
    source: &mut String,
    edit_state: &mut EditState,
    nav_scroll_id: egui::Id,
    source_epoch: u64,
    culling: Option<&ViewportCullingState>,
    scroll_rect: egui::Rect,
    viewport: egui::Rect,
) {
    reveal_arrow_nav_target(ui, nav_scroll_id, source_epoch);

    if matches!(
        session.active,
        Some(BlockRef::TableCell { .. } | BlockRef::CodeBlock { .. })
    ) {
        ui.memory_mut(|m| {
            let _ = m.data.remove_temp::<ArrowNavDir>(arrow_nav_pending_key());
        });
        return;
    }

    let mut dir: Option<ArrowNavDir> = ui.memory(|m| m.data.get_temp(arrow_nav_pending_key()));
    if dir.is_some() {
        ui.memory_mut(|m| {
            let _ = m.data.remove_temp::<ArrowNavDir>(arrow_nav_pending_key());
        });
    }

    // Container-level nav when no TextEdit boundary pending. Skip if a session
    // TextEdit still has focus — egui may leave ArrowUp/Down as `key_pressed`
    // after an in-block caret move; we must not also jump blocks.
    if dir.is_none() {
        let focused = ui.ctx().memory(|m| m.focused());
        if session
            .active
            .is_some_and(|b| focused == Some(b.widget_id(ui)))
        {
            return;
        }

        let has_nav_sel =
            ui.memory(|m| m.data.get_temp::<BlockRef>(arrow_nav_sel_key(ui)).is_some());
        let pointer_pos = ui.input(|i| i.pointer.interact_pos());
        let pointer_in_preview = pointer_pos.is_some_and(|p| scroll_rect.contains(p));
        // Pointer over another pane (e.g. Split raw) → never steal Up/Down.
        let pointer_outside_preview = pointer_pos.is_some_and(|p| !scroll_rect.contains(p));

        // Split-safe ownership: never steal keys from Raw/find/etc. when they have
        // focus. Allow preview navigation when the pointer is over the preview and
        // focus is absent or on a rendered display-sense; keep navigating from the
        // last selection after Enter (keyboard-only OK when the pointer is not
        // clearly over another pane).
        let owns_keyboard = match focused {
            None => {
                if pointer_outside_preview {
                    false
                } else {
                    pointer_in_preview || has_nav_sel
                }
            }
            Some(fid) => {
                is_rendered_display_nav_focus(session, ui, fid) && !pointer_outside_preview
            }
        };

        if owns_keyboard {
            dir = ui.input(|i| {
                if i.modifiers.any() {
                    return None;
                }
                if i.key_pressed(Key::ArrowUp) {
                    Some(ArrowNavDir::Up)
                } else if i.key_pressed(Key::ArrowDown) {
                    Some(ArrowNavDir::Down)
                } else {
                    None
                }
            });
            if let Some(d) = dir {
                consume_vertical_arrow(ui, d);
            }
        }
    }

    let Some(dir) = dir else {
        return;
    };

    let blocks = ui.memory(|m| {
        m.data
            .get_temp::<Vec<BlockRef>>(arrow_nav_blocks_key())
            .unwrap_or_default()
    });
    if blocks.is_empty() {
        return;
    }

    let current = {
        let nav_sel = ui.memory(|m| m.data.get_temp::<BlockRef>(arrow_nav_sel_key(ui)));
        session
            .active
            .or(nav_sel)
            .filter(|b| !matches!(b, BlockRef::TableCell { .. }))
    };

    let Some(target) = adjacent_navigable(&blocks, current, dir) else {
        return;
    };

    let target_line = block_start_line(target);
    // One line per block-to-block move (source lines, 1-indexed): QA evidence that a
    // key press moved the caret even when a screenshot misses the blinking caret.
    debug!(
        "Rendered arrow nav {:?}: line {:?} -> line {}",
        dir,
        current.map(block_start_line),
        target_line
    );
    if let Some(cs) = culling {
        if let Some(idx) = cs
            .block_line_ranges
            .iter()
            .position(|&(s, e)| s <= target_line && target_line <= e)
        {
            let top = cs.block_start_y.get(idx).copied();
            let height = cs.block_heights.get(idx).copied().unwrap_or(0.0);
            if let Some(offset) = top.and_then(|top| {
                arrow_nav_scroll_offset(top, top + height, viewport, cs.total_height)
            }) {
                ui.memory_mut(|m| {
                    m.data.insert_temp(nav_scroll_id, offset);
                });
                ui.ctx().request_repaint();
            }
        }
    }

    remember_arrow_nav_sel(ui, target);
    // The culling bounds above are per top-level block: for an item of a long
    // list they span the whole list, so the item itself may still be off-screen.
    // Once its editor is drawn, `reveal_arrow_nav_target` scrolls it into view.
    let reveal: ArrowNavReveal = (
        target.widget_id(ui),
        ui.ctx().cumulative_pass_nr(),
        matches!(dir, ArrowNavDir::Down),
    );
    ui.memory_mut(|m| {
        m.data
            .insert_temp(arrow_nav_reveal_key(nav_scroll_id, source_epoch), reveal);
    });

    seed_session_block_text(session, target, source, edit_state);
    if matches!(
        target,
        BlockRef::FormattedParagraph { .. } | BlockRef::FormattedListItem { .. }
    ) {
        if let Some(state) = session.blocks.get_mut(&target) {
            state.formatted_editing = true;
        }
    }

    let cursor_char_index = match dir {
        ArrowNavDir::Down => Some(0),
        ArrowNavDir::Up => session.blocks.get(&target).map(|s| s.text.chars().count()),
    };

    session_switch_to_ui(
        ui,
        session,
        target,
        PendingActivation {
            cursor_char_index,
            request_focus: true,
        },
        source,
        edit_state,
    );
    mark_session_active_clicked_if_clicked(ui);
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
// Markdown Editor Widget
// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

/// A WYSIWYG markdown editor widget.
///
/// This widget provides two editing modes:
/// - **Raw mode**: Plain text editing of markdown source
/// - **Rendered mode**: Edit content through styled, semantic egui widgets
///
/// In rendered mode, each markdown element (headings, paragraphs, lists, etc.)
/// is rendered as an editable widget. Edits are synchronized back to the
/// underlying markdown source.
///
/// # Example
///
/// ```ignore
/// let output = MarkdownEditor::new(&mut content)
///     .mode(EditorMode::Rendered)
///     .font_size(14.0)
///     .show(ui);
/// ```
pub struct MarkdownEditor<'a> {
    /// The markdown content being edited
    content: &'a mut String,
    /// Current editing mode
    mode: EditorMode,
    /// Font size for the editor
    font_size: f32,
    /// Font family for the editor
    font_family: EditorFont,
    /// Whether word wrap is enabled
    word_wrap: bool,
    /// Theme for styling
    theme: Theme,
    /// User accent (matches Settings.accent_color)
    accent_rgb: [u8; 3],
    /// Custom ID for the editor
    id: Option<egui::Id>,
    /// Line number to scroll to (1-indexed, from outline navigation)
    scroll_to_line: Option<usize>,
    /// Pending scroll offset to apply (for sync scrolling on mode switch)
    pending_scroll_offset: Option<f32>,
    /// Maximum line width setting for centering text column
    max_line_width: MaxLineWidth,
    /// Whether Zen Mode is enabled (centered text column)
    zen_mode: bool,
    /// Maximum column width in characters for Zen Mode centering
    zen_max_column_width: f32,
    /// CJK paragraph first-line indentation
    paragraph_indent: ParagraphIndent,
    /// Vertical spacing between headers in rendered view
    header_spacing: HeaderSpacing,
    /// File context for wikilink resolution (current file dir + workspace root)
    wikilink_context: Option<WikilinkContext>,
    /// Treat soft breaks as hard line breaks in rendered view
    strict_line_breaks: bool,
    /// Draw `$...$` / `$$...$$` in the preview. Off paints the delimited source.
    render_math: bool,
    /// Search match byte ranges for overlay highlighting in rendered view
    search_highlights: Option<Vec<(usize, usize)>>,
    /// Index of the currently focused search match
    current_search_match: usize,
    /// When true, scroll the rendered viewport to the current search match (#175)
    scroll_to_search_match: bool,
    /// Gating and cwd for running fenced code from the preview (optional).
    code_execution: Option<CodeExecutionUi>,
    /// External-invalidation epoch from tab state; scopes rendered widget ids (see PRD).
    source_epoch: u64,
    /// When true, rendered-view mutations are blocked (preview lock #144).
    preview_locked: bool,
}

/// Context for resolving wikilinks to actual files during rendering.
/// Stored in egui memory per-frame so `render_wikilink` can check file existence.
#[derive(Debug, Clone)]
pub struct WikilinkContext {
    /// Directory of the currently open file (for relative resolution)
    pub current_dir: Option<PathBuf>,
    /// Workspace root (for workspace-wide resolution)
    pub workspace_root: Option<PathBuf>,
}

impl<'a> MarkdownEditor<'a> {
    /// Create a new markdown editor for the given content.
    pub fn new(content: &'a mut String) -> Self {
        Self {
            content,
            mode: EditorMode::Raw,
            font_size: 14.0,
            font_family: EditorFont::default(),
            word_wrap: true,
            theme: Theme::Light,
            accent_rgb: crate::theme::accent::DEFAULT_ACCENT_RGB,
            id: None,
            scroll_to_line: None,
            pending_scroll_offset: None,
            max_line_width: MaxLineWidth::Off,
            zen_mode: false,
            zen_max_column_width: 80.0,
            paragraph_indent: ParagraphIndent::Off,
            header_spacing: HeaderSpacing::default(),
            wikilink_context: None,
            strict_line_breaks: false,
            render_math: true,
            search_highlights: None,
            current_search_match: 0,
            scroll_to_search_match: false,
            code_execution: None,
            source_epoch: 0,
            preview_locked: false,
        }
    }

    /// Set the editing mode.
    #[must_use]
    pub fn mode(mut self, mode: EditorMode) -> Self {
        self.mode = mode;
        self
    }

    /// Set the font size.
    #[must_use]
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = size;
        self
    }

    /// Set whether word wrap is enabled.
    #[must_use]
    pub fn word_wrap(mut self, wrap: bool) -> Self {
        self.word_wrap = wrap;
        self
    }

    /// Set the theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    /// Set the font family.
    #[must_use]
    pub fn font_family(mut self, font_family: EditorFont) -> Self {
        self.font_family = font_family;
        self
    }

    /// Set a custom ID for the editor.
    #[must_use]
    pub fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// Set a line to scroll to (1-indexed, for outline navigation).
    #[must_use]
    pub fn scroll_to_line(mut self, line: Option<usize>) -> Self {
        self.scroll_to_line = line;
        self
    }

    /// Set a pending scroll offset to apply (for sync scrolling on mode switch).
    #[must_use]
    pub fn pending_scroll_offset(mut self, offset: Option<f32>) -> Self {
        self.pending_scroll_offset = offset;
        self
    }

    /// Set the maximum line width for text centering.
    ///
    /// When enabled and the viewport is wider than the specified width,
    /// text is constrained to that width and centered horizontally.
    #[must_use]
    pub fn max_line_width(mut self, width: MaxLineWidth) -> Self {
        self.max_line_width = width;
        self
    }

    /// Enable Zen Mode with centered text column.
    ///
    /// When enabled, the text content is centered horizontally with a maximum
    /// column width (in characters), while the editor background fills the available space.
    /// Zen Mode takes priority over max_line_width setting.
    #[must_use]
    pub fn zen_mode(mut self, enabled: bool, max_column_width: f32) -> Self {
        self.zen_mode = enabled;
        self.zen_max_column_width = max_column_width;
        self
    }

    /// Set the CJK paragraph first-line indentation.
    ///
    /// When enabled, paragraphs in rendered view will have first-line indentation
    /// following Chinese (2em) or Japanese (1em) typography conventions.
    #[must_use]
    pub fn paragraph_indent(mut self, indent: ParagraphIndent) -> Self {
        self.paragraph_indent = indent;
        self
    }

    /// Set the vertical spacing between headers in rendered view.
    #[must_use]
    pub fn header_spacing(mut self, spacing: HeaderSpacing) -> Self {
        self.header_spacing = spacing;
        self
    }

    /// Set the wikilink resolution context (current file directory and workspace root).
    ///
    /// When provided, wikilinks that cannot be resolved to existing files are
    /// rendered with a distinct "broken link" visual style.
    #[must_use]
    pub fn wikilink_context(mut self, ctx: WikilinkContext) -> Self {
        self.wikilink_context = Some(ctx);
        self
    }

    #[must_use]
    pub fn accent_rgb(mut self, rgb: [u8; 3]) -> Self {
        self.accent_rgb = rgb;
        self
    }

    /// Set strict line breaks mode.
    ///
    /// When enabled, soft breaks (single newlines) in markdown source are
    /// rendered as hard line breaks instead of being collapsed to spaces.
    #[must_use]
    pub fn strict_line_breaks(mut self, enabled: bool) -> Self {
        self.strict_line_breaks = enabled;
        self
    }

    /// Draw `$...$` / `$$...$$` in the preview. Off paints the delimited source.
    #[must_use]
    pub fn render_math(mut self, enabled: bool) -> Self {
        self.render_math = enabled;
        self
    }

    /// Set search highlights to render as overlays in the rendered view.
    #[must_use]
    pub fn search_highlights(mut self, matches: Vec<(usize, usize)>, current: usize) -> Self {
        self.search_highlights = Some(matches);
        self.current_search_match = current;
        self
    }

    /// Scroll the rendered viewport so the current search match is visible (#175).
    ///
    /// Maps the current match byte offset to a source line and reuses the same
    /// `scroll_to_line` offset calculation used by outline navigation.
    #[must_use]
    pub fn scroll_to_search_match(mut self, scroll: bool) -> Self {
        self.scroll_to_search_match = scroll;
        self
    }

    /// Apply settings to the editor widget.
    #[must_use]
    pub fn with_settings(mut self, settings: &Settings) -> Self {
        self.font_size = settings.font_size;
        self.font_family = settings
            .rendered_font_family
            .clone()
            .unwrap_or_else(|| settings.font_family.clone());
        self.word_wrap = settings.word_wrap;
        self.theme = settings.theme;
        self.max_line_width = settings.max_line_width;
        self.paragraph_indent = settings.paragraph_indent;
        self.strict_line_breaks = settings.strict_line_breaks;
        self.render_math = settings.render_math;
        self.accent_rgb = settings.accent_color;
        self.code_execution = Some(CodeExecutionUi::from_settings(settings));
        self
    }

    /// Snapshot for code-block **Run** (preview cwd, timeouts, and permission flags).
    #[must_use]
    pub fn code_execution(mut self, ctx: CodeExecutionUi) -> Self {
        self.code_execution = Some(ctx);
        self
    }

    /// Per-tab external invalidation epoch for stable rendered widget ids.
    ///
    /// Bumps only on raw edits, undo/redo, reload, etc. — not on rendered WYSIWYG commits.
    #[must_use]
    pub fn source_epoch(mut self, epoch: u64) -> Self {
        self.source_epoch = epoch;
        self
    }

    /// Block rendered-view WYSIWYG mutations while keeping read-only interactions.
    #[must_use]
    pub fn preview_locked(mut self, locked: bool) -> Self {
        self.preview_locked = locked;
        self
    }

    /// Show the editor widget and return the output.
    pub fn show(self, ui: &mut Ui) -> MarkdownEditorOutput {
        let id = self.id.unwrap_or_else(|| ui.id().with("markdown_editor"));
        let accent = Color32::from_rgb(self.accent_rgb[0], self.accent_rgb[1], self.accent_rgb[2]);
        ui.ctx().data_mut(|d| {
            d.insert_temp(crate::markdown::markdown_accent_temp_id(), accent);
        });
        let colors = EditorColors::from_theme(self.theme, ui.visuals(), accent);

        match self.mode {
            EditorMode::Raw => self.show_raw_editor(ui, id),
            EditorMode::Rendered => self.show_rendered_editor(ui, id, &colors),
        }
    }

    /// Show the raw text editor (plain markdown editing).
    fn show_raw_editor(self, ui: &mut Ui, id: egui::Id) -> MarkdownEditorOutput {
        let font_size = self.font_size;
        let word_wrap = self.word_wrap;
        let editor_font = self.font_family.clone();

        let font_family = fonts::get_styled_font_family(false, false, &editor_font);

        let scroll_output = ScrollArea::vertical()
            .id_salt(id.with("scroll"))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let font_family_clone = font_family.clone();
                let mut layouter = move |ui: &Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| {
                    let text = buf.as_str();
                    let font_id = FontId::new(font_size, font_family_clone.clone());
                    let layout_job = if word_wrap {
                        egui::text::LayoutJob::simple(
                            text.to_owned(),
                            font_id,
                            ui.visuals().text_color(),
                            wrap_width,
                        )
                    } else {
                        egui::text::LayoutJob::simple_singleline(
                            text.to_owned(),
                            font_id,
                            ui.visuals().text_color(),
                        )
                    };
                    ui.fonts_mut(|f| f.layout_job(layout_job))
                };

                TextEdit::multiline(self.content)
                    .id(id)
                    .frame(egui::Frame::NONE)
                    .font(FontId::new(font_size, font_family.clone()))
                    .desired_width(f32::INFINITY)
                    .layouter(&mut layouter)
                    .show(ui)
            });

        let text_output = scroll_output.inner;
        let changed = text_output.response.changed();

        let cursor_position = if let Some(cursor_range) = text_output.cursor_range {
            let cursor = cursor_range.primary;
            char_index_to_line_col(self.content, cursor.index)
        } else {
            (0, 0)
        };

        if changed {
            debug!("Raw editor content changed");
        }

        MarkdownEditorOutput {
            response: text_output.response.response,
            changed,
            undo_recorded: false,
            cursor_position: Some(cursor_position),
            mode: EditorMode::Raw,
            focused_element: None, // Raw mode doesn't use element tracking
            scroll_offset: scroll_output.state.offset.y,
            content_height: scroll_output.content_size.y,
            viewport_height: scroll_output.inner_rect.height(),
            line_mappings: Vec::new(), // Raw mode doesn't need line mappings
            wikilink_clicked: None,    // Raw mode doesn't have clickable wikilinks
        }
    }

    /// Show the WYSIWYG rendered editor.
    ///
    /// Rendered block editing is coordinated by [`RenderedEditSession`](crate::markdown::rendered_session::RenderedEditSession).
    /// See `docs/technical/markdown/rendered-edit-session.md`.
    fn show_rendered_editor(
        self,
        ui: &mut Ui,
        id: egui::Id,
        colors: &EditorColors,
    ) -> MarkdownEditorOutput {
        rendered_commit_undo::begin_frame(ui.ctx());

        ui.ctx().data_mut(|d| {
            d.insert_temp(
                crate::markdown::preview_locked_temp_id(),
                self.preview_locked,
            );
        });

        let mut edit_state = EditState::new();
        let mut structural_state = StructuralEditState::new();

        // Clear the link click consumed flag at start of each frame
        // This prevents stale flags from previous frames affecting edit mode entry
        ui.memory_mut(|mem| {
            mem.data
                .remove::<bool>(egui::Id::new("link_click_consumed_this_frame"));
        });

        // Store wikilink resolution context in egui memory so render_wikilink can access it
        if let Some(ctx) = &self.wikilink_context {
            ui.memory_mut(|mem| {
                mem.data
                    .insert_temp(egui::Id::new("wikilink_resolution_context"), ctx.clone());
            });
        }

        // Store strict line breaks flag in egui memory for render_inline_node
        ui.memory_mut(|mem| {
            mem.data
                .insert_temp(egui::Id::new("strict_line_breaks"), self.strict_line_breaks);
        });
        ui.ctx().data_mut(|data| {
            data.insert_temp(
                crate::markdown::math::render_math_temp_id(),
                self.render_math,
            );
        });

        // Tab-scoped id for mermaid_block memory keys (unifies Split/Rendered).
        ui.memory_mut(|mem| {
            mem.data
                .insert_temp(egui::Id::new("ferrite.rendered_editor_id"), id);
        });
        ui.ctx().data_mut(|d| {
            d.insert_temp(id.with("commit_source_epoch"), self.source_epoch);
        });

        let code_exec_ctx = self
            .code_execution
            .clone()
            .unwrap_or_else(CodeExecutionUi::disabled);
        ui.memory_mut(|mem| {
            mem.data.insert_temp(
                crate::markdown::code_execution::code_execution_ctx_id(),
                code_exec_ctx,
            );
        });

        // Parse the markdown content (cached by blake3 hash â€” skips re-parse when unchanged)
        let doc = match cache::get_or_parse(self.content) {
            Ok(doc) => doc,
            Err(e) => {
                ui.colored_label(Color32::RED, format!("Parse error: {}", e));
                return self.show_raw_editor(ui, id);
            }
        };

        // Arrow nav (#170): O(nodes) navigable list — no layout; shared by boundary leaves.
        let navigable_blocks = collect_navigable_blocks(&doc.root);
        ui.memory_mut(|mem| {
            mem.data
                .insert_temp(arrow_nav_blocks_key(), navigable_blocks);
        });

        // DEBUG: Document structure logging removed - was too verbose (every frame)
        // Enable manually if needed for debugging:
        // debug!("[LIST_DEBUG] Document has {} top-level nodes", doc.root.children.len());

        // Calculate scroll offset for outline navigation / find-match (#175).
        // Uses same calculation as Raw mode for consistency:
        // - 1-indexed line input, converted to 0-indexed
        // - Position at 1/4 from top (better visibility than 1/3)
        // Find next/prev takes priority over outline when both are set.
        let effective_scroll_line = if self.scroll_to_search_match {
            search_match_source_line(
                self.content,
                self.search_highlights.as_deref().unwrap_or(&[]),
                self.current_search_match,
            )
            .or(self.scroll_to_line)
        } else {
            self.scroll_to_line
        };
        let target_scroll_offset: Option<f32> = if let Some(target_line) = effective_scroll_line {
            let font_id = FontId::new(
                self.font_size,
                fonts::get_styled_font_family(false, false, &self.font_family),
            );
            let line_height = ui.fonts_mut(|f| f.row_height(&font_id));
            let viewport_height = ui.available_height();
            // Convert 1-indexed to 0-indexed for calculation
            let line_index = target_line.saturating_sub(1);
            let target_y = line_index as f32 * line_height;
            // Position at 1/4 from top for better visibility tolerance
            Some((target_y - viewport_height * 0.25).max(0.0))
        } else {
            None
        };

        // Check for pending navigation scroll from nav buttons (stored in previous frame)
        let nav_scroll_id = id.with("nav_scroll_target");
        let pending_nav_scroll: Option<f32> = ui.memory(|mem| mem.data.get_temp(nav_scroll_id));
        if pending_nav_scroll.is_some() {
            // Clear the pending scroll after reading it
            ui.memory_mut(|mem| {
                mem.data.remove::<f32>(nav_scroll_id);
            });
        }

        // Ctrl+Scroll Zoom: detect before ScrollArea consumes the scroll events.
        // While a Mermaid popup is open, the popup owns wheel input locally.
        let popup_open = MermaidPopupState::is_open(ui.ctx());
        let ctrl_scroll_zoom: Option<bool> = if popup_open {
            None
        } else {
            ui.input(|i| {
                if !i.modifiers.command {
                    return None;
                }
                for event in &i.events {
                    if let egui::Event::MouseWheel { delta, .. } = event {
                        if delta.y.abs() > 0.01 {
                            return Some(delta.y > 0.0);
                        }
                    }
                }
                None
            })
        };

        if let Some(is_zoom_in) = ctrl_scroll_zoom {
            if is_zoom_in {
                egui::gui_zoom::zoom_in(ui.ctx());
            } else {
                egui::gui_zoom::zoom_out(ui.ctx());
            }
            ui.input_mut(|i| {
                i.smooth_scroll_delta = egui::Vec2::ZERO;
                i.events.retain(|e| {
                    !matches!(e, egui::Event::MouseWheel { modifiers, .. } if modifiers.command)
                });
            });
        }

        // Ctrl+Home / Ctrl+End: jump to document start/end in Rendered view.
        // Inline TextEdits would otherwise consume these keys and only navigate
        // within the focused block, which is not what users expect.
        let (doc_jump_home, doc_jump_end) = ui.input(|i| {
            if !i.modifiers.command {
                return (false, false);
            }
            (i.key_pressed(Key::Home), i.key_pressed(Key::End))
        });
        let doc_edge_scroll: Option<f32> = if doc_jump_home {
            Some(0.0)
        } else if doc_jump_end {
            // Use cached content height from the prior frame's culling state so we
            // land precisely at the bottom. f32::INFINITY breaks egui's scrollbar
            // math; a finite fallback gets clamped to the real max by egui.
            let total_h: Option<f32> = ui.memory(|mem| {
                mem.data
                    .get_temp::<ViewportCullingState>(id.with("viewport_culling"))
                    .map(|s| s.total_height)
            });
            Some(total_h.unwrap_or(1.0e9))
        } else {
            None
        };
        if doc_edge_scroll.is_some() {
            cancel_arrow_nav_reveal(ui, nav_scroll_id, self.source_epoch);
            ui.input_mut(|i| {
                i.events.retain(|e| {
                    !matches!(
                        e,
                        egui::Event::Key {
                            key: Key::Home | Key::End,
                            pressed: true,
                            modifiers,
                            ..
                        } if modifiers.command
                    )
                });
            });
        }

        // Navigation buttons (top-right of the scroll area): Top, Middle, Bottom.
        // Handled before the scroll area, so a click cancels a pending arrow-move
        // reveal before `apply_pending_arrow_navigation` can scroll to it. They are
        // placed from the previous pass's viewport and content height; the target
        // offset is applied next pass through `nav_scroll_id`.
        let nav_buttons_rect_id = id.with("nav_buttons_rect");
        let nav_buttons_at: Option<(egui::Rect, f32)> =
            ui.memory(|mem| mem.data.get_temp(nav_buttons_rect_id));
        if let Some((viewport_rect, content_height)) = nav_buttons_at {
            let is_dark_mode = ui.visuals().dark_mode;
            // A child that takes no space, so the scroll area keeps its place.
            let mut nav_ui = ui.new_child(egui::UiBuilder::new().id_salt("rendered_nav_buttons"));
            let nav_action = render_nav_buttons(&mut nav_ui, viewport_rect, is_dark_mode);
            if nav_action != NavAction::None {
                cancel_arrow_nav_reveal(ui, nav_scroll_id, self.source_epoch);
                let viewport_height = viewport_rect.height();
                let target_offset = match nav_action {
                    NavAction::Top => 0.0,
                    // Center the middle of the document in the viewport
                    NavAction::Middle => (content_height / 2.0 - viewport_height / 2.0).max(0.0),
                    NavAction::Bottom => (content_height - viewport_height).max(0.0),
                    NavAction::None => 0.0, // unreachable
                };
                ui.memory_mut(|mem| {
                    mem.data.insert_temp(nav_scroll_id, target_offset);
                });
                ui.ctx().request_repaint();
            }
        }

        // Render the document in a scroll area
        let mut scroll_area = ScrollArea::vertical()
            .id_salt(id.with("rendered_scroll"))
            .auto_shrink([false, false]);

        let height_fixup_id = id.with("rendered_height_fixup");
        let scroll_cooldown_id = id.with("rendered_scroll_cooldown");
        let user_scrolling = is_active_scroll_input(ui);
        if user_scrolling {
            cancel_arrow_nav_reveal(ui, nav_scroll_id, self.source_epoch);
            ui.memory_mut(|mem| {
                mem.data.insert_temp(scroll_cooldown_id, Instant::now());
            });
            ui.memory_mut(|mem| mem.data.remove::<f32>(height_fixup_id));
        } else if let Some(offset) = ui.memory(|mem| mem.data.get_temp::<f32>(height_fixup_id)) {
            ui.memory_mut(|mem| mem.data.remove::<f32>(height_fixup_id));
            scroll_area = scroll_area.vertical_scroll_offset(offset);
        }
        let within_scroll_cooldown = ui
            .memory(|mem| mem.data.get_temp::<Instant>(scroll_cooldown_id))
            .is_some_and(|t| t.elapsed() < Duration::from_millis(200));

        // Priority order for scroll offset:
        // 0. Ctrl+Home / Ctrl+End (highest — explicit user navigation)
        // 1. Nav button scroll (from previous frame)
        // 2. Pending scroll offset from mode switch / find match (#175)
        // 3. Target scroll offset from outline navigation / find match fallback
        if let Some(offset) = doc_edge_scroll {
            scroll_area = scroll_area.vertical_scroll_offset(offset);
        } else if let Some(offset) = pending_nav_scroll {
            scroll_area = scroll_area.vertical_scroll_offset(offset);
            log::debug!(
                "Applied nav button scroll offset in rendered mode: {}",
                offset
            );
        } else if let Some(offset) = self.pending_scroll_offset {
            scroll_area = scroll_area.vertical_scroll_offset(offset);
            log::debug!("Applied pending scroll offset in rendered mode: {}", offset);
        } else if let Some(offset) = target_scroll_offset {
            scroll_area = scroll_area.vertical_scroll_offset(offset);
        }

        // Hash of current content — used only for viewport culling / height-cache invalidation.
        // Widget identity is scoped by (editor_id, source_epoch) so rendered commits do not
        // reset egui focus. See `docs/technical/markdown/rendered-widget-identity.md`.
        let content_hash = {
            use std::collections::hash_map::DefaultHasher;
            use std::hash::{Hash, Hasher};
            let mut hasher = DefaultHasher::new();
            self.content.hash(&mut hasher);
            hasher.finish()
        };
        let source_epoch = self.source_epoch;
        let mut rendered_session = rendered_session::load_for_epoch(ui, id, source_epoch);
        rendered_session
            .note_source_line_breaks(self.content.bytes().filter(|&b| b == b'\n').count());

        if self.preview_locked && rendered_session.active.is_some() {
            let mut noop = |_: BlockRef, _: &mut rendered_session::BlockEditState| {};
            rendered_session.close_active(CommitPolicy::Discard, &mut noop);
        }

        // Collect line mappings during render for scroll sync
        let mut line_mappings: Vec<LineMapping> = Vec::new();

        // Calculate content width and centering margin. A configured max line
        // width should behave as a responsive reading column in rendered view,
        // not as a left-pinned block outside Zen mode.
        let char_width = self.font_size * 0.6; // Approximate average character width
        let outer_available_width = ui.available_width();

        let (content_margin, effective_content_width) =
            if let Some(max_width_px) = self.max_line_width.to_pixels(char_width) {
                // max_line_width is set - constrain width
                // Cap to available width to prevent overflow
                let effective_width = max_width_px.min(outer_available_width);

                let margin = if outer_available_width > effective_width {
                    (outer_available_width - effective_width) / 2.0
                } else {
                    0.0
                };
                (margin, Some(effective_width))
            } else {
                // No max_line_width set - use full available width, no centering
                (0.0, None)
            };

        // â”€â”€ Viewport culling state â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
        let culling_id = id.with("viewport_culling");
        let culling_state: Option<ViewportCullingState> =
            ui.memory(|mem| mem.data.get_temp(culling_id));
        let previous_total_height = culling_state.as_ref().map(|cs| cs.total_height);

        let block_count = doc.root.children.len();
        let block_line_ranges = block_line_ranges_from_nodes(&doc.root.children);
        let block_structure_valid = culling_state.as_ref().map_or(false, |s| {
            s.block_heights.len() == block_count
                && (s.available_width - outer_available_width).abs() < 1.0
                && block_structure_matches(&s.block_line_ranges, &doc.root.children)
        });
        let has_valid_heights = culling_state.as_ref().map_or(false, |s| {
            s.content_hash == content_hash
                && s.block_heights.len() == block_count
                && (s.available_width - outer_available_width).abs() < 1.0
        }) || block_structure_valid;

        // Accumulator for the updated culling state (populated inside the closure).
        let mut new_culling: Option<ViewportCullingState> = None;

        let scroll_output = scroll_area.show_viewport(ui, |ui, viewport| {
            // Tell the scroll area the total content height so the scrollbar
            // range is correct even when most blocks are culled.
            if let Some(ref cs) = culling_state {
                if has_valid_heights {
                    ui.set_min_height(cs.total_height);
                }
            }

            ui.push_id(id, |ui| {
                ui.push_id(source_epoch, |ui| {
                    // All block widget ids derive from this scope, regardless of how
                    // deeply the block's own `Ui` is nested (QA ISS-64).
                    rendered_session::set_rendered_widget_scope(ui);
                    ui.memory_mut(|mem| {
                        mem.data.insert_temp(session_active_clicked_key(ui), false);
                    });
                    ui.horizontal(|ui| {
                        if content_margin > 0.0 {
                            ui.add_space(content_margin);
                        }

                        let content_width = effective_content_width.unwrap_or(ui.available_width());
                        ui.vertical(|ui| {
                            ui.set_max_width(content_width);
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, BLOCK_ITEM_SPACING_Y);

                            if has_valid_heights && block_count > 0 {
                                // â”€â”€ Fast path: cull off-screen blocks â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
                                let cs = culling_state.as_ref().unwrap();

                                let vis_top = (viewport.min.y - VIEWPORT_OVERSCAN_PX).max(0.0);
                                let vis_bottom = viewport.max.y + VIEWPORT_OVERSCAN_PX;

                                let first_vis = cs
                                    .block_start_y
                                    .partition_point(|&y| y <= vis_top)
                                    .saturating_sub(1);
                                let last_vis = cs
                                    .block_start_y
                                    .partition_point(|&y| y < vis_bottom)
                                    .min(block_count)
                                    .saturating_sub(1);

                                if first_vis > 0 {
                                    let pre = (cs.block_start_y[first_vis] - BLOCK_ITEM_SPACING_Y)
                                        .max(0.0);
                                    ui.allocate_space(Vec2::new(content_width, pre));
                                }

                                // Track which visible blocks got newly measured so we
                                // can refine the culling state afterwards.
                                let mut updated_heights = cs.block_heights.clone();
                                let mut updated_measured = cs.block_measured.clone();
                                let mut new_measures_this_frame: usize = 0;
                                let line_offsets = line_start_byte_offsets(self.content);
                                let rp_hash =
                                    cache::render_params_hash(content_width, self.font_size);

                                let is_dark_mode = ui.visuals().dark_mode;

                                for i in first_vis..=last_vis.min(block_count.saturating_sub(1)) {
                                    let node = &doc.root.children[i];
                                    let y_before = ui.cursor().top();
                                    let block_left = ui.cursor().left();

                                    render_node(
                                        ui,
                                        node,
                                        self.content,
                                        &mut edit_state,
                                        &mut rendered_session,
                                        colors,
                                        self.font_size,
                                        &self.font_family,
                                        0,
                                        self.paragraph_indent,
                                        self.header_spacing,
                                    );

                                    let y_after = ui.cursor().top();
                                    let height = (y_after - y_before).max(1.0);

                                    // Paint search highlight overlays on this block
                                    if let Some(ref highlights) = self.search_highlights {
                                        let is_table = matches!(
                                            node.node_type,
                                            MarkdownNodeType::Table { .. }
                                        );
                                        paint_rendered_search_highlights(
                                            ui,
                                            highlights,
                                            self.current_search_match,
                                            self.content,
                                            &line_offsets,
                                            node.start_line,
                                            node.end_line,
                                            y_before,
                                            y_after,
                                            block_left,
                                            block_left + content_width,
                                            is_table,
                                            is_dark_mode,
                                        );
                                    }

                                    if !updated_measured[i] {
                                        let s = block_source_slice(
                                            self.content,
                                            &line_offsets,
                                            node.start_line,
                                            node.end_line,
                                        );
                                        cache::insert_block_height(s, rp_hash, height);
                                        updated_heights[i] = height;
                                        updated_measured[i] = true;
                                        new_measures_this_frame += 1;
                                    } else if (height - updated_heights[i]).abs() > 0.5 {
                                        updated_heights[i] = height;
                                    }

                                    line_mappings.push(LineMapping {
                                        start_line: node.start_line,
                                        end_line: node.end_line,
                                        rendered_y: cs.block_start_y[i],
                                        rendered_height: updated_heights[i],
                                    });
                                }

                                let after_idx = last_vis + 1;
                                if after_idx < block_count {
                                    let rendered_end =
                                        cs.block_start_y[last_vis] + updated_heights[last_vis];
                                    let post =
                                        (cs.total_height - rendered_end - BLOCK_ITEM_SPACING_Y)
                                            .max(0.0);
                                    ui.allocate_space(Vec2::new(content_width, post));
                                }

                                for i in 0..first_vis {
                                    line_mappings.push(LineMapping {
                                        start_line: doc.root.children[i].start_line,
                                        end_line: doc.root.children[i].end_line,
                                        rendered_y: cs.block_start_y[i],
                                        rendered_height: updated_heights[i],
                                    });
                                }
                                for i in (last_vis + 1)..block_count {
                                    line_mappings.push(LineMapping {
                                        start_line: doc.root.children[i].start_line,
                                        end_line: doc.root.children[i].end_line,
                                        rendered_y: cs.block_start_y[i],
                                        rendered_height: updated_heights[i],
                                    });
                                }

                                // If any heights changed, rebuild start_y and total_height.
                                if new_measures_this_frame > 0 {
                                    let mut start_y = Vec::with_capacity(block_count);
                                    let mut y = 0.0f32;
                                    for (i, &h) in updated_heights.iter().enumerate() {
                                        start_y.push(y);
                                        y += h;
                                        if i + 1 < block_count {
                                            y += BLOCK_ITEM_SPACING_Y;
                                        }
                                    }
                                    new_culling = Some(ViewportCullingState {
                                        content_hash,
                                        available_width: outer_available_width,
                                        block_start_y: start_y,
                                        block_heights: updated_heights,
                                        total_height: y,
                                        block_measured: updated_measured,
                                        block_line_ranges: block_line_ranges.clone(),
                                    });
                                    // Still have unmeasured blocks â€” request another frame
                                    // so the progressive pass continues.
                                    if new_culling
                                        .as_ref()
                                        .unwrap()
                                        .block_measured
                                        .iter()
                                        .any(|&m| !m)
                                    {
                                        ui.ctx().request_repaint();
                                    }
                                }
                            } else {
                                // â”€â”€ Bootstrap / lazy measurement pass â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
                                // Build a ViewportCullingState immediately using a mix
                                // of block-height cache hits, heuristic estimates, and a
                                // limited number of real renders (budget-capped).
                                let line_offsets = line_start_byte_offsets(self.content);
                                let rp_hash =
                                    cache::render_params_hash(content_width, self.font_size);

                                let mut boot_heights: Vec<f32> = Vec::with_capacity(block_count);
                                let mut boot_measured: Vec<bool> = Vec::with_capacity(block_count);

                                // Phase 1: Determine height for every block from cache
                                // or heuristic, without rendering anything.
                                for node in &doc.root.children {
                                    let cached_h = {
                                        let s = block_source_slice(
                                            self.content,
                                            &line_offsets,
                                            node.start_line,
                                            node.end_line,
                                        );
                                        cache::get_block_height(s, rp_hash)
                                    };
                                    match cached_h {
                                        Some(h) => {
                                            boot_heights.push(h);
                                            boot_measured.push(true);
                                        }
                                        None => {
                                            let est = estimate_block_height(
                                                node.start_line,
                                                node.end_line,
                                            );
                                            boot_heights.push(est);
                                            boot_measured.push(false);
                                        }
                                    }
                                }

                                // Phase 2: Build start_y from the heights.
                                let mut boot_start_y: Vec<f32> = Vec::with_capacity(block_count);
                                {
                                    let mut y = 0.0f32;
                                    for (i, &h) in boot_heights.iter().enumerate() {
                                        boot_start_y.push(y);
                                        y += h;
                                        if i + 1 < block_count {
                                            y += BLOCK_ITEM_SPACING_Y;
                                        }
                                    }
                                }
                                let boot_total: f32 = if block_count > 0 {
                                    boot_start_y[block_count - 1] + boot_heights[block_count - 1]
                                } else {
                                    0.0
                                };

                                // Set the min height so the scrollbar approximates the
                                // full document even on the very first frame.
                                ui.set_min_height(boot_total);

                                // Phase 3: Render only the viewport-visible blocks,
                                // capped by the render budget.
                                // NOTE: When block_count == 0 (empty document) the inclusive
                                // range `first_vis..=last_vis` below would otherwise iterate
                                // once and panic on `doc.root.children[0]`. See issue #127.
                                let vis_top = (viewport.min.y - VIEWPORT_OVERSCAN_PX).max(0.0);
                                let vis_bottom = viewport.max.y + VIEWPORT_OVERSCAN_PX;

                                let first_vis = boot_start_y
                                    .partition_point(|&y| y <= vis_top)
                                    .saturating_sub(1);
                                let last_vis = boot_start_y
                                    .partition_point(|&y| y < vis_bottom)
                                    .min(block_count)
                                    .saturating_sub(1);

                                if block_count > 0 && first_vis > 0 {
                                    let pre =
                                        (boot_start_y[first_vis] - BLOCK_ITEM_SPACING_Y).max(0.0);
                                    ui.allocate_space(Vec2::new(content_width, pre));
                                }

                                let mut new_measures: usize = 0;
                                let boot_is_dark = ui.visuals().dark_mode;
                                // Use a half-open range so an empty document
                                // (block_count == 0) yields an empty iterator
                                // rather than accessing children[0].
                                let render_end = (last_vis + 1).min(block_count);
                                for i in first_vis..render_end {
                                    let node = &doc.root.children[i];
                                    let y_before = ui.cursor().top();
                                    let block_left = ui.cursor().left();

                                    let within_budget =
                                        new_measures < MAX_NEW_MEASUREMENTS_PER_FRAME;

                                    if boot_measured[i] || within_budget {
                                        render_node(
                                            ui,
                                            node,
                                            self.content,
                                            &mut edit_state,
                                            &mut rendered_session,
                                            colors,
                                            self.font_size,
                                            &self.font_family,
                                            0,
                                            self.paragraph_indent,
                                            self.header_spacing,
                                        );
                                        let y_after = ui.cursor().top();
                                        let h = (y_after - y_before).max(1.0);

                                        // Paint search highlight overlays on this block
                                        if let Some(ref highlights) = self.search_highlights {
                                            let is_table = matches!(
                                                node.node_type,
                                                MarkdownNodeType::Table { .. }
                                            );
                                            paint_rendered_search_highlights(
                                                ui,
                                                highlights,
                                                self.current_search_match,
                                                self.content,
                                                &line_offsets,
                                                node.start_line,
                                                node.end_line,
                                                y_before,
                                                y_after,
                                                block_left,
                                                block_left + content_width,
                                                is_table,
                                                boot_is_dark,
                                            );
                                        }

                                        if !boot_measured[i] {
                                            new_measures += 1;
                                        }
                                        let s = block_source_slice(
                                            self.content,
                                            &line_offsets,
                                            node.start_line,
                                            node.end_line,
                                        );
                                        cache::insert_block_height(s, rp_hash, h);
                                        boot_heights[i] = h;
                                        boot_measured[i] = true;
                                    } else {
                                        ui.allocate_space(Vec2::new(
                                            content_width,
                                            boot_heights[i],
                                        ));
                                    }

                                    line_mappings.push(LineMapping {
                                        start_line: node.start_line,
                                        end_line: node.end_line,
                                        rendered_y: boot_start_y[i],
                                        rendered_height: boot_heights[i],
                                    });
                                }

                                let after_idx = last_vis + 1;
                                if after_idx < block_count {
                                    let rendered_end =
                                        boot_start_y[last_vis] + boot_heights[last_vis];
                                    let post =
                                        (boot_total - rendered_end - BLOCK_ITEM_SPACING_Y).max(0.0);
                                    ui.allocate_space(Vec2::new(content_width, post));
                                }

                                // Off-screen line mappings for scroll sync.
                                for i in 0..first_vis {
                                    line_mappings.push(LineMapping {
                                        start_line: doc.root.children[i].start_line,
                                        end_line: doc.root.children[i].end_line,
                                        rendered_y: boot_start_y[i],
                                        rendered_height: boot_heights[i],
                                    });
                                }
                                for i in (last_vis + 1)..block_count {
                                    line_mappings.push(LineMapping {
                                        start_line: doc.root.children[i].start_line,
                                        end_line: doc.root.children[i].end_line,
                                        rendered_y: boot_start_y[i],
                                        rendered_height: boot_heights[i],
                                    });
                                }

                                // Rebuild start_y in case visible-block heights changed.
                                let mut final_start_y: Vec<f32> = Vec::with_capacity(block_count);
                                {
                                    let mut y = 0.0f32;
                                    for (i, &h) in boot_heights.iter().enumerate() {
                                        final_start_y.push(y);
                                        y += h;
                                        if i + 1 < block_count {
                                            y += BLOCK_ITEM_SPACING_Y;
                                        }
                                    }
                                }
                                let final_total: f32 = if block_count > 0 {
                                    final_start_y[block_count - 1] + boot_heights[block_count - 1]
                                } else {
                                    0.0
                                };

                                new_culling = Some(ViewportCullingState {
                                    content_hash,
                                    available_width: outer_available_width,
                                    block_start_y: final_start_y,
                                    block_heights: boot_heights,
                                    total_height: final_total,
                                    block_measured: boot_measured,
                                    block_line_ranges: block_line_ranges.clone(),
                                });

                                if new_culling
                                    .as_ref()
                                    .unwrap()
                                    .block_measured
                                    .iter()
                                    .any(|&m| !m)
                                {
                                    ui.ctx().request_repaint();
                                }
                            }

                            let _ = &structural_state;
                        });

                        if content_margin > 0.0 {
                            ui.add_space(content_margin);
                        }
                    });

                    session_dismiss_if_clicked_outside(
                        ui,
                        &mut rendered_session,
                        self.content,
                        &mut edit_state,
                    );

                    // A locked preview has no caret to move: Up/Down scroll it
                    // instead (handled after the scroll area, QA ISS-76).
                    if !self.preview_locked {
                        let culling_for_nav = new_culling.as_ref().or(culling_state.as_ref());
                        apply_pending_arrow_navigation(
                            ui,
                            &mut rendered_session,
                            self.content,
                            &mut edit_state,
                            nav_scroll_id,
                            source_epoch,
                            culling_for_nav,
                            ui.clip_rect(),
                            viewport,
                        );
                    }

                    ui.allocate_response(Vec2::ZERO, egui::Sense::focusable_noninteractive())
                })
                .inner
            })
            .inner
        });

        let rendered_caret = rendered_session_caret_position(ui, &rendered_session, self.content);

        // Preview lock: ArrowUp/Down scroll the read-only view. Applied next frame
        // through the nav-button scroll target, like the Top/Middle/Bottom buttons.
        if self.preview_locked {
            let net_presses_down =
                take_locked_preview_arrow_presses(ui, &rendered_session, scroll_output.inner_rect);
            let max_offset = scroll_output.content_size.y - scroll_output.inner_rect.height();
            if let Some(target) = locked_preview_arrow_scroll_target(
                scroll_output.state.offset.y,
                net_presses_down,
                self.font_size * LOCKED_PREVIEW_ARROW_SCROLL_LINES,
                max_offset,
            ) {
                ui.memory_mut(|mem| {
                    mem.data.insert_temp(nav_scroll_id, target);
                });
                ui.ctx().request_repaint();
            }
        }

        rendered_session::save_for_epoch(ui, id, source_epoch, rendered_session);

        // â”€â”€ Persist culling state â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
        if let Some(cs) = new_culling {
            if let Some(old_total) = previous_total_height {
                if (old_total - cs.total_height).abs() > 1.0 {
                    let viewport_h = scroll_output.inner_rect.height();
                    let max_old = (old_total - viewport_h).max(0.0);
                    let max_new = (cs.total_height - viewport_h).max(0.0);
                    let cur = scroll_output.state.offset.y;
                    let still_scrolling = is_active_scroll_input(ui);
                    if !still_scrolling && !within_scroll_cooldown && max_old > 1.0 && max_new > 0.0
                    {
                        let ratio = (cur / max_old).clamp(0.0, 1.0);
                        let corrected = ratio * max_new;
                        if (corrected - cur).abs() > 1.5 {
                            ui.memory_mut(|mem| {
                                mem.data.insert_temp(height_fixup_id, corrected);
                            });
                            ui.ctx().request_repaint();
                        }
                    }
                }
            }
            ui.memory_mut(|mem| {
                mem.data.insert_temp(culling_id, cs);
            });
        } else if block_structure_valid {
            if let Some(ref cs) = culling_state {
                if cs.content_hash != content_hash {
                    let mut updated = cs.clone();
                    updated.content_hash = content_hash;
                    ui.memory_mut(|mem| {
                        mem.data.insert_temp(culling_id, updated);
                    });
                }
            }
        }

        // Where the nav buttons go next pass (see their handling before the scroll area).
        ui.memory_mut(|mem| {
            mem.data.insert_temp(
                nav_buttons_rect_id,
                (scroll_output.inner_rect, scroll_output.content_size.y),
            );
        });

        // Apply any pending structural edits
        let mut structural_changed = false;
        if let Some(pending_edit) = structural_state.take_pending_edit() {
            if !self.preview_locked && pending_edit.performed {
                *self.content = pending_edit.new_source;
                structural_changed = true;
                debug!(
                    "Applied structural edit, cursor at line {}",
                    pending_edit.cursor_position.line
                );
            }
        }

        // Check if any nodes were modified and rebuild markdown if needed
        let content_changed = edit_state.any_modified() && !self.preview_locked;
        if content_changed {
            rebuild_markdown(self.content, &edit_state, "");
            debug!("WYSIWYG editor content changed, rebuilt markdown");
        }

        let changed = content_changed || structural_changed;

        // Get focused element info for formatting commands
        let focused_element = edit_state.get_focused_element(self.content);

        // Check if a wikilink was clicked this frame
        let wikilink_id = egui::Id::new("wikilink_clicked_target");
        let wikilink_clicked = ui.memory(|mem| mem.data.get_temp::<String>(wikilink_id));
        if wikilink_clicked.is_some() {
            ui.memory_mut(|mem| {
                mem.data.remove::<String>(wikilink_id);
            });
        }

        // The culled render paths push visible blocks first and off-screen blocks
        // afterwards. Consumers (`SyncScrollState`, Find, outline nav) binary-search
        // these by `start_line`, so the output must be sorted by source order.
        line_mappings.sort_unstable_by_key(|m| m.start_line);

        MarkdownEditorOutput {
            response: scroll_output.inner,
            changed,
            undo_recorded: rendered_commit_undo::had_commits(ui.ctx()),
            cursor_position: rendered_caret,
            mode: EditorMode::Rendered,
            focused_element,
            scroll_offset: scroll_output.state.offset.y,
            content_height: scroll_output.content_size.y,
            viewport_height: scroll_output.inner_rect.height(),
            line_mappings,
            wikilink_clicked,
        }
    }
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
// Node Rendering
// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

/// Render a markdown node with structural key handling.
/// This wraps the standard rendering and adds detection of Enter, Backspace, Tab, Shift+Tab
/// to enable word processor-like editing behavior.
fn render_node_with_structural_keys(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    structural_state: &mut StructuralEditState,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
    parent_list_type: Option<&ListType>,
    list_item_index: Option<usize>,
    paragraph_indent: ParagraphIndent,
    header_spacing: HeaderSpacing,
) {
    match &node.node_type {
        MarkdownNodeType::Heading { level, .. } => {
            render_heading(
                ui,
                node,
                source,
                edit_state,
                session,
                colors,
                font_size,
                editor_font,
                *level,
                header_spacing,
                true,
            );
        }
        MarkdownNodeType::Paragraph => {
            render_paragraph_with_structural_keys(
                ui,
                node,
                source,
                edit_state,
                session,
                structural_state,
                colors,
                font_size,
                editor_font,
                indent_level,
                paragraph_indent,
            );
            ui.add_space(PARAGRAPH_TRAILING_SPACE_Y);
        }
        MarkdownNodeType::CodeBlock {
            language, literal, ..
        } => {
            render_code_block(
                ui, source, edit_state, session, colors, font_size, language, literal, node,
            );
        }
        MarkdownNodeType::BlockQuote => {
            render_blockquote_with_structural_keys(
                ui,
                node,
                source,
                edit_state,
                session,
                structural_state,
                colors,
                font_size,
                editor_font,
                indent_level,
                paragraph_indent,
                header_spacing,
            );
        }
        MarkdownNodeType::Callout {
            callout_type,
            title,
            collapsed,
        } => {
            render_callout_with_structural_keys(
                ui,
                node,
                source,
                edit_state,
                session,
                structural_state,
                colors,
                font_size,
                editor_font,
                indent_level,
                paragraph_indent,
                header_spacing,
                *callout_type,
                title.as_deref(),
                *collapsed,
            );
        }
        MarkdownNodeType::List { list_type, .. } => {
            render_list_with_structural_keys(
                ui,
                node,
                source,
                edit_state,
                session,
                structural_state,
                colors,
                font_size,
                editor_font,
                indent_level,
                list_type,
            );
        }
        MarkdownNodeType::ThematicBreak => {
            render_thematic_break(ui, colors);
        }
        MarkdownNodeType::Table { .. } => {
            render_table(
                ui,
                node,
                source,
                edit_state,
                session,
                colors,
                font_size,
                editor_font,
            );
        }
        MarkdownNodeType::FrontMatter(content) => {
            render_front_matter(ui, colors, font_size, content);
        }
        MarkdownNodeType::AlignedDiv { alignment } => {
            render_aligned_div(
                ui,
                node,
                source,
                edit_state,
                session,
                colors,
                font_size,
                editor_font,
                indent_level,
                paragraph_indent,
                header_spacing,
                *alignment,
            );
        }
        MarkdownNodeType::Details { summary, open } => {
            render_details(
                ui,
                node,
                source,
                edit_state,
                session,
                colors,
                font_size,
                editor_font,
                indent_level,
                paragraph_indent,
                header_spacing,
                summary,
                *open,
            );
        }
        MarkdownNodeType::LineBreak => {
            ui.add_space(font_size * 0.4);
        }
        MarkdownNodeType::HtmlBlock(html) => {
            render_unrecognized_html_block(ui, colors, html);
        }
        MarkdownNodeType::Link {
            url,
            title,
            link_kind,
        } => {
            render_link(
                ui, node, source, edit_state, colors, font_size, url, title, *link_kind,
            );
        }
        MarkdownNodeType::Wikilink { target, display } => {
            render_wikilink(ui, colors, font_size, target, display.as_deref());
        }
        MarkdownNodeType::Strong => {
            render_styled_inline(
                ui,
                node,
                source,
                edit_state,
                colors,
                font_size,
                editor_font,
                TextStyle::new().with_bold(),
            );
        }
        MarkdownNodeType::Emphasis => {
            render_styled_inline(
                ui,
                node,
                source,
                edit_state,
                colors,
                font_size,
                editor_font,
                TextStyle::new().with_italic(),
            );
        }
        MarkdownNodeType::Document => {
            for child in &node.children {
                render_node_with_structural_keys(
                    ui,
                    child,
                    source,
                    edit_state,
                    session,
                    structural_state,
                    colors,
                    font_size,
                    editor_font,
                    indent_level,
                    parent_list_type,
                    list_item_index,
                    paragraph_indent,
                    header_spacing,
                );
            }
        }
        MarkdownNodeType::Image {
            url,
            title,
            width,
            height,
        } => {
            render_image(ui, node, colors, font_size, url, title, *width, *height);
        }
        MarkdownNodeType::VideoEmbed(info) => {
            render_video_embed(ui, node, info, source, edit_state, colors, font_size);
        }
        MarkdownNodeType::Item => {
            // List items are handled by render_list_with_structural_keys
        }
        MarkdownNodeType::TableRow { .. } | MarkdownNodeType::TableCell => {
            // Tables handled by render_table
        }
        _ => {
            let text = node.text_content();
            if !text.is_empty() {
                ui.label(&text);
            }
        }
    }
}

/// Render a markdown node as an editable egui widget.
/// (Legacy function for backward compatibility - without structural key handling)
fn render_node(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
    paragraph_indent: ParagraphIndent,
    header_spacing: HeaderSpacing,
) {
    match &node.node_type {
        MarkdownNodeType::Heading { level, .. } => {
            render_heading(
                ui,
                node,
                source,
                edit_state,
                session,
                colors,
                font_size,
                editor_font,
                *level,
                header_spacing,
                false,
            );
        }
        MarkdownNodeType::Paragraph => {
            render_paragraph(
                ui,
                node,
                source,
                edit_state,
                session,
                colors,
                font_size,
                editor_font,
                indent_level,
                paragraph_indent,
            );
            ui.add_space(PARAGRAPH_TRAILING_SPACE_Y);
        }
        MarkdownNodeType::CodeBlock {
            language, literal, ..
        } => {
            render_code_block(
                ui, source, edit_state, session, colors, font_size, language, literal, node,
            );
        }
        MarkdownNodeType::BlockQuote => {
            render_blockquote(
                ui,
                node,
                source,
                edit_state,
                session,
                colors,
                font_size,
                editor_font,
                indent_level,
                paragraph_indent,
                header_spacing,
            );
        }
        MarkdownNodeType::Callout {
            callout_type,
            title,
            collapsed,
        } => {
            render_callout(
                ui,
                node,
                source,
                edit_state,
                session,
                colors,
                font_size,
                editor_font,
                indent_level,
                paragraph_indent,
                header_spacing,
                *callout_type,
                title.as_deref(),
                *collapsed,
            );
        }
        MarkdownNodeType::List { list_type, .. } => {
            render_list(
                ui,
                node,
                source,
                edit_state,
                session,
                colors,
                font_size,
                editor_font,
                indent_level,
                list_type,
            );
        }
        MarkdownNodeType::ThematicBreak => {
            render_thematic_break(ui, colors);
        }
        MarkdownNodeType::Table { .. } => {
            render_table(
                ui,
                node,
                source,
                edit_state,
                session,
                colors,
                font_size,
                editor_font,
            );
        }
        MarkdownNodeType::FrontMatter(content) => {
            render_front_matter(ui, colors, font_size, content);
        }
        MarkdownNodeType::AlignedDiv { alignment } => {
            render_aligned_div(
                ui,
                node,
                source,
                edit_state,
                session,
                colors,
                font_size,
                editor_font,
                indent_level,
                paragraph_indent,
                header_spacing,
                *alignment,
            );
        }
        MarkdownNodeType::Details { summary, open } => {
            render_details(
                ui,
                node,
                source,
                edit_state,
                session,
                colors,
                font_size,
                editor_font,
                indent_level,
                paragraph_indent,
                header_spacing,
                summary,
                *open,
            );
        }
        MarkdownNodeType::LineBreak => {
            ui.add_space(font_size * 0.4);
        }
        MarkdownNodeType::HtmlBlock(html) => {
            render_unrecognized_html_block(ui, colors, html);
        }
        MarkdownNodeType::Link {
            url,
            title,
            link_kind,
        } => {
            render_link(
                ui, node, source, edit_state, colors, font_size, url, title, *link_kind,
            );
        }
        MarkdownNodeType::Wikilink { target, display } => {
            render_wikilink(ui, colors, font_size, target, display.as_deref());
        }
        MarkdownNodeType::Strong => {
            // Render strong (bold) with proper style accumulation for nested formatting
            render_styled_inline(
                ui,
                node,
                source,
                edit_state,
                colors,
                font_size,
                editor_font,
                TextStyle::new().with_bold(),
            );
        }
        MarkdownNodeType::Emphasis => {
            // Render emphasis (italic) with proper style accumulation for nested formatting
            render_styled_inline(
                ui,
                node,
                source,
                edit_state,
                colors,
                font_size,
                editor_font,
                TextStyle::new().with_italic(),
            );
        }
        // Skip container nodes that are handled by their parents
        MarkdownNodeType::Document => {
            for child in &node.children {
                render_node(
                    ui,
                    child,
                    source,
                    edit_state,
                    session,
                    colors,
                    font_size,
                    editor_font,
                    indent_level,
                    paragraph_indent,
                    header_spacing,
                );
            }
        }
        MarkdownNodeType::Image {
            url,
            title,
            width,
            height,
        } => {
            render_image(ui, node, colors, font_size, url, title, *width, *height);
        }
        MarkdownNodeType::VideoEmbed(info) => {
            render_video_embed(ui, node, info, source, edit_state, colors, font_size);
        }
        MarkdownNodeType::Item => {
            // Handled by render_list
        }
        MarkdownNodeType::TableRow { .. } | MarkdownNodeType::TableCell => {
            // Handled by render_table
        }
        _ => {
            // For other inline nodes, render as text if they have content
            let text = node.text_content();
            if !text.is_empty() {
                ui.label(&text);
            }
        }
    }
}

/// Get (top_margin, bottom_margin) in pixels for a heading level and spacing preset.
fn header_margins(spacing: HeaderSpacing, level: HeadingLevel) -> (f32, f32) {
    let (base_top, base_bottom) = match level {
        HeadingLevel::H1 => (8.0, 0.0),
        HeadingLevel::H2 => (6.0, 0.0),
        _ => (4.0, 0.0),
    };
    match spacing {
        HeaderSpacing::Compact => (base_top * 0.5, 0.0),
        HeaderSpacing::Normal => (base_top, base_bottom),
        HeaderSpacing::Relaxed => (
            base_top * 1.5,
            match level {
                HeadingLevel::H1 => 6.0,
                HeadingLevel::H2 => 4.0,
                _ => 2.0,
            },
        ),
    }
}

/// Derive heading level from the `#` markers after any container prefix.
///
/// `None` when the 1-indexed `line` does not exist or carries no `#` marker —
/// i.e. it is not an ATX heading any more (the source shifted under a stale
/// session block). Callers must not invent an H1 for such a line.
fn heading_level_from_source(source: &str, line: usize) -> Option<HeadingLevel> {
    let l = source.lines().nth(line.saturating_sub(1))?;
    let (_, content) = split_container_prefix(l);
    let count = content.chars().take_while(|&c| c == '#').count();
    if count == 0 {
        return None;
    }
    Some(HeadingLevel::from(count.min(6) as u8))
}

/// Prefer the Heading AST node's level; fall back to counting `#` after the prefix.
///
/// `None` means the target line is not a heading in either view; the commit
/// must be skipped instead of overwriting whatever is on that line.
fn heading_level_for_commit(source: &str, block: BlockRef, line: usize) -> Option<HeadingLevel> {
    cache::get_or_parse(source)
        .ok()
        .and_then(|doc| {
            find_block_node_for_ref(&doc.root, block, line).and_then(|node| match node.node_type {
                MarkdownNodeType::Heading { level, .. } => Some(level),
                _ => None,
            })
        })
        .or_else(|| heading_level_from_source(source, line))
}

/// Inclusive AST end line for a session block, preferring `edit_state` then the parsed doc.
///
/// Viewport-culled in-frame commits may have no `edit_state` node; falling back to a
/// single-line span would leave stale trailing source lines.
fn ast_end_line_for_session_block(
    source: &str,
    block: BlockRef,
    line: usize,
    edit_state: &EditState,
) -> usize {
    edit_state
        .nodes
        .iter()
        .find(|n| n.start_line == line)
        .map(|n| n.end_line)
        .or_else(|| {
            cache::get_or_parse(source).ok().and_then(|doc| {
                find_block_node_for_ref(&doc.root, block, line)
                    .map(|n| session_block_node_end_line(n, block, line))
            })
        })
        .unwrap_or(line)
}

/// Last source line of `node` that a commit of `block` may replace.
///
/// For a list item only a paragraph's span is item text: a container fallback node
/// (item or list) also covers nested lists, so its span stops at the marker line.
fn session_block_node_end_line(node: &MarkdownNode, block: BlockRef, line: usize) -> usize {
    match block {
        BlockRef::ListItem { .. } | BlockRef::FormattedListItem { .. }
            if !matches!(node.node_type, MarkdownNodeType::Paragraph) =>
        {
            line
        }
        _ => node.end_line,
    }
}

fn mark_line_modified(edit_state: &mut EditState, line: usize) {
    if let Some(node) = edit_state.nodes.iter_mut().find(|n| n.start_line == line) {
        node.modified = true;
    }
}

/// 1-indexed inclusive end of a block that starts at `start_line` and spans `rows`
/// source lines; `start_line - 1` (an empty range) when it spans none.
fn block_end_line(start_line: usize, rows: usize) -> usize {
    start_line.saturating_add(rows).saturating_sub(1)
}

/// Inclusive end line of the source lines a session block occupies right now —
/// the range its next write replaces.
///
/// While the block is open that is what it last wrote (`source_rows`), not the AST
/// span: the buffer may have gained a row since it was seeded, and a written row can
/// end the paragraph node early. Guessing the old span from the new text instead
/// overwrote the line after a paragraph whenever the buffer grew.
fn session_block_source_end_line(
    source: &str,
    block: BlockRef,
    line: usize,
    state: &rendered_session::BlockEditState,
    edit_state: &EditState,
) -> usize {
    match state.source_rows {
        Some(rows) => block_end_line(line, rows),
        None => ast_end_line_for_session_block(source, block, line, edit_state),
    }
}

/// Record a block write: the rows it now occupies, for the next write and for
/// `edit_state` readers later in this frame.
fn note_block_written(
    state: &mut rendered_session::BlockEditState,
    edit_state: &mut EditState,
    line: usize,
    rows: usize,
) {
    state.source_rows = Some(rows);
    if let Some(node) = edit_state.nodes.iter_mut().find(|n| n.start_line == line) {
        node.modified = true;
        node.end_line = block_end_line(line, rows).max(line);
    }
}

/// Write a session block buffer to source (headings, paragraphs, list items, formatted variants).
///
/// For [`BlockRef::TableCell`] the buffer is not committed directly — the cell text lives in the
/// `EditableTable` widget, not in `BlockEditState`. Instead this records a one-shot force-commit
/// signal so the table flushes its buffered edits on its next render.
///
/// Paragraph and list-item writes record the rows they wrote in `state.source_rows`.
fn write_session_block_to_source(
    ctx: &egui::Context,
    block: BlockRef,
    state: &mut rendered_session::BlockEditState,
    source: &mut String,
    edit_state: &mut EditState,
) {
    match block {
        BlockRef::Heading { line, .. } => {
            let prefix = split_container_prefix(source_line_at(source, line))
                .0
                .to_string();
            // Guard: a session block seeded for a heading can outlive the line
            // it pointed at (an earlier commit inserted lines above it). Writing
            // `format_heading` into a non-heading line duplicated a heading into
            // a blank line (QA ISS-65); refuse instead.
            let Some(commit_level) = heading_level_for_commit(source, block, line) else {
                log::warn!(
                    "Skipping heading commit: source line {} is not a heading any more \
                     (stale session block {:?})",
                    line,
                    block
                );
                return;
            };
            update_source_line(
                source,
                line,
                &format!("{prefix}{}", format_heading(&state.text, commit_level)),
            );
            mark_line_modified(edit_state, line);
        }
        BlockRef::Paragraph { line } | BlockRef::FormattedParagraph { line, .. } => {
            let end_line = session_block_source_end_line(source, block, line, state, edit_state);
            let rows = update_source_range(source, line, end_line, &state.text);
            note_block_written(state, edit_state, line, rows);
        }
        BlockRef::ListItem { line, .. } | BlockRef::FormattedListItem { line, .. } => {
            // The buffer holds one row per source line of the item; write them
            // all back (joining them here dropped every continuation line).
            let text = list_item_commit_text(&state.text);
            let end_line = session_block_source_end_line(source, block, line, state, edit_state);
            let rows = update_list_item_source_range(source, line, end_line, &text);
            note_block_written(state, edit_state, line, rows);
        }
        BlockRef::TableCell { table_line, .. } => {
            // Table cell text is owned by EditableTable, not BlockEditState. Signal the
            // table to flush dirty edits on its next render so leaving a cell for a
            // heading/paragraph/list item commits buffered cell changes synchronously.
            crate::markdown::widgets::signal_table_force_commit(ctx, table_line);
        }
        BlockRef::CodeBlock { .. } => {
            // Draft lives in `CodeBlockData` temp storage; commit via Done / blur path.
        }
    }
}

fn block_start_line(block: BlockRef) -> usize {
    match block {
        BlockRef::Heading { line, .. }
        | BlockRef::Paragraph { line }
        | BlockRef::ListItem { line, .. }
        | BlockRef::FormattedParagraph { line, .. }
        | BlockRef::FormattedListItem { line, .. } => line,
        BlockRef::TableCell { table_line, .. } => table_line,
        BlockRef::CodeBlock { start_line, .. } => start_line,
    }
}

/// Map a caret inside a rendered block's edit buffer to a 0-indexed source
/// `(line, column)` for the status bar (QA ISS-77).
///
/// `block_text` is the block's session buffer and `caret_char_index` the caret's
/// char offset into it. Buffer rows map 1:1 onto source lines from the block's
/// start line; the column is shifted by what the buffer omits from that source
/// line (quote/list prefix, plus the ATX `#` marker on a heading's first row).
/// Headings with inline markup are approximate: their buffer holds plain text.
///
/// Returns `None` for table cells and code blocks, whose text lives outside the
/// session buffers.
fn rendered_caret_source_position(
    source: &str,
    block: BlockRef,
    block_text: &str,
    caret_char_index: usize,
) -> Option<(usize, usize)> {
    let (is_heading, is_list_item) = match block {
        BlockRef::Heading { .. } => (true, false),
        BlockRef::Paragraph { .. } | BlockRef::FormattedParagraph { .. } => (false, false),
        BlockRef::ListItem { .. } | BlockRef::FormattedListItem { .. } => (false, true),
        BlockRef::TableCell { .. } | BlockRef::CodeBlock { .. } => return None,
    };
    // `BlockRef` lines are 1-indexed; the status bar position is 0-indexed.
    let first_line = block_start_line(block).checked_sub(1)?;

    let (row, col_in_row) =
        block_text
            .chars()
            .take(caret_char_index)
            .fold((0usize, 0usize), |(row, col), ch| {
                if ch == '\n' {
                    (row + 1, 0)
                } else {
                    (row, col + 1)
                }
            });
    let line = first_line + row;

    let omitted_prefix_chars = source
        .lines()
        .nth(line)
        .map(|source_line| {
            if row > 0 {
                // Continuation rows omit their indent and quote markers, nothing else.
                return continuation_indent(source_line).chars().count();
            }
            let (prefix, content) = if is_list_item {
                split_list_item_prefix(source_line)
            } else {
                split_container_prefix(source_line)
            };
            let marker_chars = if is_heading && row == 0 {
                let after_marker = content.trim_start().trim_start_matches('#').trim_start();
                content.chars().count() - after_marker.chars().count()
            } else {
                0
            };
            prefix.chars().count() + marker_chars
        })
        .unwrap_or(0);

    Some((line, omitted_prefix_chars + col_in_row))
}

/// Source position of the caret in the block being edited in Rendered mode, if any.
fn rendered_session_caret_position(
    ui: &Ui,
    session: &RenderedEditSession,
    source: &str,
) -> Option<(usize, usize)> {
    let block = session.active?;
    let block_text = &session.blocks.get(&block)?.text;
    let caret = egui::text_edit::TextEditState::load(ui.ctx(), block.widget_id(ui))?
        .cursor
        .char_range()?
        .primary
        .index;
    rendered_caret_source_position(source, block, block_text, caret)
}

/// True when `node` is the kind of AST node the render path created `block`
/// from: headings map to `Heading`, paragraph and list-item blocks map to the
/// (inner) `Paragraph` node whose span the render path registers, and table
/// cells map to the containing `Table`.
fn node_matches_block_ref(node: &MarkdownNode, block: BlockRef) -> bool {
    match block {
        BlockRef::Heading { .. } => {
            matches!(node.node_type, MarkdownNodeType::Heading { .. })
        }
        BlockRef::Paragraph { .. }
        | BlockRef::FormattedParagraph { .. }
        | BlockRef::ListItem { .. }
        | BlockRef::FormattedListItem { .. } => {
            matches!(node.node_type, MarkdownNodeType::Paragraph)
        }
        BlockRef::TableCell { .. } => matches!(node.node_type, MarkdownNodeType::Table { .. }),
        BlockRef::CodeBlock { .. } => matches!(node.node_type, MarkdownNodeType::CodeBlock { .. }),
    }
}

/// Resolve the AST node `block` refers to, preferring an exact node-type
/// match at the block's start line.
///
/// Container nodes (blockquotes, lists, callouts) share their start line with
/// their first child, so a purely positional pre-order search would return
/// e.g. the whole `BlockQuote` for `> # Title` — seeding the edit session
/// with the quote's concatenated text and corrupting the document on commit.
/// The positional search remains only as a fallback for block kinds without
/// a matching node in the parsed doc.
fn find_block_node_for_ref<'a>(
    root: &'a MarkdownNode,
    block: BlockRef,
    line: usize,
) -> Option<&'a MarkdownNode> {
    fn typed_search<'a>(
        node: &'a MarkdownNode,
        block: BlockRef,
        line: usize,
    ) -> Option<&'a MarkdownNode> {
        if node.start_line == line && node_matches_block_ref(node, block) {
            return Some(node);
        }
        for child in &node.children {
            if let Some(found) = typed_search(child, block, line) {
                return Some(found);
            }
        }
        None
    }
    typed_search(root, block, line).or_else(|| find_block_node_at_line(root, line))
}

fn find_block_node_at_line<'a>(node: &'a MarkdownNode, line: usize) -> Option<&'a MarkdownNode> {
    // Never match the Document root: it also starts at line 1, so a line-1
    // block would otherwise resolve to the whole document span.
    if node.start_line == line && !matches!(node.node_type, MarkdownNodeType::Document) {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_block_node_at_line(child, line) {
            return Some(found);
        }
    }
    None
}

/// Seed one AST node into `edit_state` so flush commits can resolve block spans.
fn seed_edit_state_for_active_block(
    edit_state: &mut EditState,
    doc: &MarkdownDocument,
    block: BlockRef,
    source: &str,
) {
    let line = block_start_line(block);
    let Some(node) = find_block_node_for_ref(&doc.root, block, line) else {
        return;
    };
    let (text, end_line) = match block {
        BlockRef::Heading { .. } => (
            crate::markdown::parser::heading_plain_text(node),
            node.end_line,
        ),
        BlockRef::ListItem { .. } | BlockRef::FormattedListItem { .. } => {
            // The registered span is the range a commit replaces, so it must not
            // cover nested lists either.
            let end = session_block_node_end_line(node, block, line);
            (extract_list_item_content(source, line, end), end)
        }
        _ => (
            extract_paragraph_content(source, node.start_line, node.end_line),
            node.end_line,
        ),
    };
    edit_state.add_node(text, node.start_line, end_line);
}

/// Commit session buffers and widget-backed table/code edits into `tab.content`.
///
/// Call before save, close, or other paths that read `tab.content` while a rendered
/// edit is still in progress (including when the tab is in Raw view).
pub fn commit_pending_rendered_edits_for_tab(
    ctx: &egui::Context,
    tab: &mut crate::state::Tab,
) -> bool {
    if tab.is_special() || tab.is_large_file() {
        return false;
    }

    let before = tab.materialize_text();
    let mut content = before.clone();
    let editor_id = rendered_session::rendered_editor_id(tab.id);
    let source_epoch = tab.source_epoch();

    ctx.data_mut(|d| {
        d.insert_temp(
            crate::markdown::preview_locked_temp_id(),
            tab.is_preview_locked(),
        );
    });

    rendered_commit_undo::begin_frame(ctx);
    tab.prepare_undo_snapshot_hashed();

    let mut session = rendered_session::load_for_epoch_ctx(ctx, editor_id, source_epoch);
    if let Some(active) = session.active {
        let is_dirty = session
            .blocks
            .get(&active)
            .map(|s| s.dirty)
            .unwrap_or(false);
        if is_dirty {
            let mut edit_state = EditState::new();
            if let Ok(doc) = cache::get_or_parse(&content) {
                seed_edit_state_for_active_block(&mut edit_state, &doc, active, &content);
            }
            let mut commit = |block: BlockRef, state: &mut rendered_session::BlockEditState| {
                commit_session_block(ctx, block, state, &mut content, &mut edit_state);
            };
            session.commit_active(&mut commit);
        }
    }

    commit_persisted_widget_edits(ctx, &mut content, editor_id, source_epoch);

    rendered_session::save_for_epoch_ctx(ctx, editor_id, source_epoch, session);
    let changed = content != before;
    if changed {
        let _ = tab.install_text(content);
    }
    tab.apply_rendered_commit_undo_entries(rendered_commit_undo::take_pending_commits(ctx));

    changed
}

/// Document text including in-progress rendered edits, without writing `tab.content`.
///
/// Status-bar counts use this so a dirty paragraph, table cell, or code block is
/// visible before the next commit. Returns `None` when nothing is pending.
pub fn rendered_session_pending_text(
    ctx: &egui::Context,
    tab: &crate::state::Tab,
) -> Option<String> {
    use crate::config::ViewMode;

    if tab.is_special() || tab.is_large_file() {
        return None;
    }

    let editor_id = rendered_session::rendered_editor_id(tab.id);
    let source_epoch = tab.source_epoch();
    let session = rendered_session::load_for_epoch_ctx(ctx, editor_id, source_epoch);
    let session_dirty = session
        .active
        .filter(|active| session.blocks.get(active).is_some_and(|state| state.dirty));
    let rendered_view = matches!(tab.view_mode, ViewMode::Rendered | ViewMode::Split);
    if session_dirty.is_none() && !rendered_view {
        return None;
    }

    let original = tab.materialize_text();
    let mut content = original.clone();
    if let Some(active) = session_dirty {
        if !matches!(active, BlockRef::TableCell { .. }) {
            // A preview on a copy of the content: the session itself is left as it was.
            if let Some(mut state) = session.blocks.get(&active).cloned() {
                let mut edit_state = EditState::new();
                if let Ok(doc) = cache::get_or_parse(&content) {
                    seed_edit_state_for_active_block(&mut edit_state, &doc, active, &content);
                }
                write_session_block_to_source(
                    ctx,
                    active,
                    &mut state,
                    &mut content,
                    &mut edit_state,
                );
            }
        }
    }
    overlay_persisted_widget_edits(ctx, &mut content, editor_id, source_epoch);
    (content != original).then_some(content)
}

/// Apply in-progress table and code-block widget buffers onto a content copy.
fn overlay_persisted_widget_edits(
    ctx: &egui::Context,
    content: &mut String,
    editor_id: egui::Id,
    source_epoch: u64,
) {
    use crate::markdown::parser::MarkdownNodeType;
    use crate::markdown::widgets::{CodeBlockData, TableData, TableEditState};

    let Ok(doc) = cache::get_or_parse(content) else {
        return;
    };

    enum OverlayEdit {
        Table {
            start: usize,
            end: usize,
            markdown: String,
        },
        Code {
            start: usize,
            end: usize,
            language: String,
            code: String,
        },
    }

    let mut replacements = Vec::new();
    visit_table_and_codeblock_nodes(
        &doc.root,
        &mut |node: &MarkdownNode| match &node.node_type {
            MarkdownNodeType::Table { .. } => {
                let key =
                    rendered_session::persist_table_key(editor_id, source_epoch, node.start_line);
                let (data, edit): (Option<TableData>, Option<TableEditState>) = ctx.data(|d| {
                    (
                        d.get_temp(key.with("data")),
                        d.get_temp(key.with("edit_state")),
                    )
                });
                let Some(data) = data else {
                    return;
                };
                if !edit.is_some_and(|e| e.content_modified) {
                    return;
                }
                replacements.push(OverlayEdit::Table {
                    start: node.start_line,
                    end: node.end_line,
                    markdown: data.to_markdown(),
                });
            }
            MarkdownNodeType::CodeBlock { .. } => {
                let key = rendered_session::persist_codeblock_key(
                    editor_id,
                    source_epoch,
                    node.start_line,
                );
                let Some(data): Option<CodeBlockData> = ctx.data(|d| d.get_temp(key)) else {
                    return;
                };
                if !data.is_editing || !data.is_modified() {
                    return;
                }
                replacements.push(OverlayEdit::Code {
                    start: node.start_line,
                    end: node.end_line,
                    language: data.language,
                    code: data.code,
                });
            }
            _ => {}
        },
    );

    // Later blocks keep their original line numbers if earlier blocks change length.
    for edit in replacements.into_iter().rev() {
        match edit {
            OverlayEdit::Table {
                start,
                end,
                markdown,
            } => update_table_in_source(content, start, end, &markdown),
            OverlayEdit::Code {
                start,
                end,
                language,
                code,
            } => update_code_block(content, start, end, &language, &code),
        }
    }
}

/// Test helper: persist a modified table cell so commit/snapshot paths can see it.
#[cfg(test)]
pub(crate) fn seed_dirty_table_cell(ctx: &egui::Context, tab: &crate::state::Tab, cell_text: &str) {
    use crate::markdown::parser::MarkdownNodeType;
    use crate::markdown::widgets::{TableData, TableEditState};

    let doc = cache::get_or_parse(&tab.materialize_text()).expect("parse table");
    let table_node = doc
        .root
        .children
        .iter()
        .find(|n| matches!(n.node_type, MarkdownNodeType::Table { .. }))
        .expect("table node");
    let mut table = TableData::from_node(table_node);
    table.rows[1][0].text = cell_text.to_string();
    let editor_id = rendered_session::rendered_editor_id(tab.id);
    let key =
        rendered_session::persist_table_key(editor_id, tab.source_epoch(), table_node.start_line);
    let mut edit_state = TableEditState::default();
    edit_state.content_modified = true;
    ctx.data_mut(|d| {
        d.insert_temp(key.with("data"), table);
        d.insert_temp(key.with("edit_state"), edit_state);
    });
}

/// Flush any dirty active rendered-edit block into `tab.content`.
///
/// Call before view-mode toggle, tab switch, save, close, or window focus loss so
/// in-progress WYSIWYG edits reach source without requiring focus to leave the block.
pub fn flush_rendered_edit_session(ctx: &egui::Context, tab: &mut crate::state::Tab) -> bool {
    commit_pending_rendered_edits_for_tab(ctx, tab)
}

/// Result of one frame of live rendered-session write-through.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct RenderedLiveFrame {
    /// Paragraph, list, heading, or table-cell text was serialized into `tab.content`.
    pub wrote_content: bool,
    /// A code block is being edited and differs from source, but content was not written.
    pub code_pending: bool,
}

/// Write dirty paragraph, list, heading, and table-cell sessions into `tab.content`.
///
/// Code blocks only set [`RenderedLiveFrame::code_pending`]. Call
/// [`crate::state::Tab::record_rendered_live_write_through`] when `wrote_content` is set
/// so undo coalesces instead of one group per keystroke.
pub(crate) fn apply_rendered_session_live_frame(
    ctx: &egui::Context,
    tab: &mut crate::state::Tab,
) -> RenderedLiveFrame {
    if tab.is_special() || tab.is_large_file() || tab.is_preview_locked() {
        return RenderedLiveFrame::default();
    }

    let editor_id = rendered_session::rendered_editor_id(tab.id);
    let source_epoch = tab.source_epoch();
    let mut session = rendered_session::load_for_epoch_ctx(ctx, editor_id, source_epoch);

    let mut wrote_content = false;
    let before = tab.materialize_text();
    let mut content = before.clone();
    // Only the active block is being typed into. Inactive blocks are committed
    // (and un-dirtied) when they close; a dirty inactive buffer is stale by
    // definition — its `line` may no longer point at the block it was seeded
    // from once an earlier commit added or removed lines (QA ISS-65 wrote a
    // heading into a blank line this way), so it must never be written here.
    let live_block = session
        .active
        .filter(|b| !matches!(b, BlockRef::TableCell { .. }))
        .and_then(|b| session.blocks.get_mut(&b).map(|s| (b, s)))
        .filter(|(_, s)| s.dirty);
    if let Some((block, state)) = live_block {
        let mut edit_state = EditState::new();
        if let Ok(doc) = cache::get_or_parse(&content) {
            seed_edit_state_for_active_block(&mut edit_state, &doc, block, &content);
        }
        let rows_before = state.source_rows;
        write_session_block_to_source(ctx, block, state, &mut content, &mut edit_state);
        if state.source_rows != rows_before {
            // Keep the rows this write occupies for the next frame's write.
            rendered_session::save_ctx(ctx, editor_id, session);
        }
    }
    write_modified_tables_through(ctx, &mut content, editor_id, source_epoch);
    if content != before {
        wrote_content = true;
        let _ = tab.install_text(content);
        tab.invalidate_modified_cache();
    }

    let code_pending = persisted_code_block_pending(ctx, &before, editor_id, source_epoch);
    RenderedLiveFrame {
        wrote_content,
        code_pending,
    }
}

/// After `MarkdownEditor::show`, sync live sessions and record undo once.
pub fn finish_rendered_content_frame(
    ctx: &egui::Context,
    tab: &mut crate::state::Tab,
    editor_changed: bool,
    undo_recorded: bool,
) {
    if rendered_session::take_codeblock_tab_undo_break(ctx) {
        tab.break_undo_group();
    }
    let pending_commits = rendered_commit_undo::take_pending_commits(ctx);
    let had_commit_undo = !pending_commits.is_empty();
    tab.apply_rendered_commit_undo_entries(pending_commits);
    let live = apply_rendered_session_live_frame(ctx, tab);
    if live.wrote_content {
        tab.record_rendered_live_write_through();
        tab.mark_content_edited();
    } else if editor_changed {
        tab.mark_content_edited();
        if !undo_recorded && !live.code_pending {
            tab.record_edit_from_snapshot();
        }
    }
    tab.set_rendered_pending_dirty(live.code_pending);
    if rendered_commit_undo::take_break_after_commit(ctx) {
        tab.break_undo_group();
    }
    if had_commit_undo {
        log::debug!("Content modified in split rendered pane, recorded for undo");
    }
}

fn write_modified_tables_through(
    ctx: &egui::Context,
    content: &mut String,
    editor_id: egui::Id,
    source_epoch: u64,
) {
    use crate::markdown::parser::MarkdownNodeType;
    use crate::markdown::widgets::{TableData, TableEditState};

    let Ok(doc) = cache::get_or_parse(content) else {
        return;
    };
    let mut tables = Vec::new();
    visit_table_and_codeblock_nodes(&doc.root, &mut |node: &MarkdownNode| {
        if matches!(node.node_type, MarkdownNodeType::Table { .. }) {
            tables.push((node.start_line, node.end_line));
        }
    });
    for (start_line, end_line) in tables.into_iter().rev() {
        let key = rendered_session::persist_table_key(editor_id, source_epoch, start_line);
        let (data, edit): (Option<TableData>, Option<TableEditState>) = ctx.data(|d| {
            (
                d.get_temp(key.with("data")),
                d.get_temp(key.with("edit_state")),
            )
        });
        let Some(data) = data else {
            continue;
        };
        if !edit.is_some_and(|e| e.content_modified) {
            continue;
        }
        let markdown = data.to_markdown();
        update_table_in_source(content, start_line, end_line, &markdown);
    }
}

fn persisted_code_block_pending(
    ctx: &egui::Context,
    content: &str,
    editor_id: egui::Id,
    source_epoch: u64,
) -> bool {
    use crate::markdown::parser::MarkdownNodeType;
    use crate::markdown::widgets::CodeBlockData;

    let Ok(doc) = cache::get_or_parse(content) else {
        return false;
    };
    let mut pending = false;
    visit_table_and_codeblock_nodes(&doc.root, &mut |node: &MarkdownNode| {
        if !matches!(node.node_type, MarkdownNodeType::CodeBlock { .. }) {
            return;
        }
        let key = rendered_session::persist_codeblock_key(editor_id, source_epoch, node.start_line);
        let Some(data): Option<CodeBlockData> = ctx.data(|d| d.get_temp(key)) else {
            return;
        };
        if data.is_editing && data.is_modified() {
            pending = true;
        }
    });
    pending
}

fn commit_persisted_widget_edits(
    ctx: &egui::Context,
    content: &mut String,
    editor_id: egui::Id,
    source_epoch: u64,
) {
    use crate::markdown::parser::MarkdownNodeType;
    use crate::markdown::widgets::{CodeBlockData, TableData, TableEditState};

    let Ok(doc) = cache::get_or_parse(content) else {
        return;
    };

    let mut edit_state = EditState::new();
    visit_table_and_codeblock_nodes(
        &doc.root,
        &mut |node: &MarkdownNode| match &node.node_type {
            MarkdownNodeType::Table { .. } => {
                let key =
                    rendered_session::persist_table_key(editor_id, source_epoch, node.start_line);
                let (data, edit): (Option<TableData>, Option<TableEditState>) = ctx.data(|d| {
                    (
                        d.get_temp(key.with("data")),
                        d.get_temp(key.with("edit_state")),
                    )
                });
                let Some(data) = data else {
                    return;
                };
                let needs_commit = edit.as_ref().map(|e| e.content_modified).unwrap_or(false);
                if !needs_commit {
                    return;
                }
                let markdown = data.to_markdown();
                rendered_commit_undo::record_source_commit(ctx, content, |source| {
                    update_table_in_source(source, node.start_line, node.end_line, &markdown);
                });
                if let Some(mut edit) = edit {
                    edit.content_modified = false;
                    ctx.data_mut(|d| d.insert_temp(key.with("edit_state"), edit));
                }
                let node_id = edit_state.add_node(markdown, node.start_line, node.end_line);
                if let Some(editable) = edit_state.get_node_mut(node_id) {
                    editable.modified = true;
                }
            }
            MarkdownNodeType::CodeBlock { .. } => {
                let key = rendered_session::persist_codeblock_key(
                    editor_id,
                    source_epoch,
                    node.start_line,
                );
                let Some(mut data): Option<CodeBlockData> = ctx.data(|d| d.get_temp(key)) else {
                    return;
                };
                if !data.is_editing || !data.is_modified() {
                    return;
                }
                let language = data.language.clone();
                let code = data.code.clone();
                rendered_commit_undo::record_source_commit(ctx, content, |source| {
                    update_code_block(source, node.start_line, node.end_line, &language, &code);
                });
                rendered_commit_undo::mark_break_after_commit(ctx);
                data.mark_saved();
                ctx.data_mut(|d| d.insert_temp(key, data));
            }
            _ => {}
        },
    );
}

fn visit_table_and_codeblock_nodes(node: &MarkdownNode, f: &mut impl FnMut(&MarkdownNode)) {
    use crate::markdown::parser::MarkdownNodeType;
    match &node.node_type {
        MarkdownNodeType::Table { .. } | MarkdownNodeType::CodeBlock { .. } => f(node),
        _ => {}
    }
    for child in &node.children {
        visit_table_and_codeblock_nodes(child, f);
    }
}

fn persist_rendered_table_widget(
    ctx: &egui::Context,
    editor_id: egui::Id,
    source_epoch: u64,
    table_line: usize,
    data: &TableData,
    edit_state: &TableEditState,
) {
    let key = rendered_session::persist_table_key(editor_id, source_epoch, table_line);
    ctx.data_mut(|d| {
        d.insert_temp(key.with("data"), data.clone());
        d.insert_temp(key.with("edit_state"), edit_state.clone());
    });
}

fn persist_rendered_codeblock_widget(
    ctx: &egui::Context,
    editor_id: egui::Id,
    source_epoch: u64,
    start_line: usize,
    data: &crate::markdown::widgets::CodeBlockData,
) {
    let key = rendered_session::persist_codeblock_key(editor_id, source_epoch, start_line);
    ctx.data_mut(|d| d.insert_temp(key, data.clone()));
}

fn rendered_editor_id_from_ui(ui: &Ui) -> egui::Id {
    ui.memory(|m| {
        m.data
            .get_temp(egui::Id::new("ferrite.rendered_editor_id"))
            .unwrap_or_else(|| ui.id())
    })
}

fn commit_source_epoch_from_ui(ui: &Ui, editor_id: egui::Id) -> u64 {
    ui.ctx()
        .data(|d| d.get_temp(editor_id.with("commit_source_epoch")))
        .unwrap_or(0)
}

/// Commit a session block to source and enqueue one logical undo step (see `rendered_commit_undo`).
fn commit_session_block(
    ctx: &egui::Context,
    block: BlockRef,
    state: &mut rendered_session::BlockEditState,
    source: &mut String,
    edit_state: &mut EditState,
) {
    if crate::markdown::preview_locked_from_ctx(ctx) {
        return;
    }
    log::trace!("commit_block: {:?}", block);
    if matches!(block, BlockRef::TableCell { .. }) {
        // Table flush may not mutate source on this frame; undo is recorded when the table
        // writes markdown in `render_table`.
        write_session_block_to_source(ctx, block, state, source, edit_state);
        return;
    }
    rendered_commit_undo::record_source_commit(ctx, source, |source| {
        write_session_block_to_source(ctx, block, state, source, edit_state);
    });
}

/// Switch active block and break the undo group before committing the previous block.
fn session_switch_to_ui(
    ui: &mut Ui,
    session: &mut RenderedEditSession,
    block: BlockRef,
    activation: PendingActivation,
    source: &mut String,
    edit_state: &mut EditState,
) {
    if crate::markdown::preview_locked_from_ui(ui) {
        return;
    }
    rendered_commit_undo::mark_break_before_next_commit(ui.ctx());
    let ctx = ui.ctx().clone();
    let mut commit = |block: BlockRef, state: &mut rendered_session::BlockEditState| {
        commit_session_block(&ctx, block, state, source, edit_state);
    };
    session.switch_to_ui(ui, block, activation, &mut commit);
}

/// Reload a formatted block's session buffer from source (Escape / discard path).
fn reload_formatted_block_from_source(
    block: BlockRef,
    state: &mut rendered_session::BlockEditState,
    source: &str,
    edit_state: &EditState,
) {
    match block {
        BlockRef::FormattedParagraph { line, .. } => {
            let end_line = edit_state
                .nodes
                .iter()
                .find(|n| n.start_line == line)
                .map(|n| n.end_line)
                .unwrap_or(line);
            state.text = extract_paragraph_content(source, line, end_line);
        }
        BlockRef::FormattedListItem { line, .. } => {
            let end_line = list_item_paragraph_end_line(source, block, line);
            state.text = extract_list_item_content(source, line, end_line);
        }
        _ => {}
    }
}

/// Reload a plain paragraph or list item session buffer from source (Escape / discard path).
fn reload_plain_block_from_source(
    block: BlockRef,
    state: &mut rendered_session::BlockEditState,
    source: &str,
    edit_state: &EditState,
) {
    match block {
        BlockRef::Paragraph { line } => {
            let end_line = edit_state
                .nodes
                .iter()
                .find(|n| n.start_line == line)
                .map(|n| n.end_line)
                .unwrap_or(line);
            state.text = extract_paragraph_content(source, line, end_line);
        }
        BlockRef::ListItem { line, .. } => {
            let end_line = list_item_paragraph_end_line(source, block, line);
            state.text = extract_list_item_content(source, line, end_line);
        }
        _ => {}
    }
}

/// Take the Enter press that ends a block edit before the TextEdit sees it, so it
/// cannot land in the buffer as a line break. Returns `true` when the caller should
/// commit and close the block.
///
/// Lists: any Enter commits+exits. Paragraphs: plain Enter commits+exits; Shift+Enter
/// is left for the TextEdit and inserts a soft line break preserved on commit.
///
/// `reject_new_newlines` is set for list items here and in the block editors below:
/// their buffer keeps the line breaks of a hard-wrapped item, but an edit cannot add
/// one (see `strip_inserted_newlines`).
fn take_block_commit_enter(
    ui: &mut Ui,
    session: &RenderedEditSession,
    block_ref: BlockRef,
    reject_new_newlines: bool,
) -> bool {
    if crate::markdown::preview_locked_from_ui(ui) || session.active != Some(block_ref) {
        return false;
    }
    let widget_id = block_ref.widget_id(ui);
    if !ui.memory(|mem| mem.has_focus(widget_id)) {
        return false;
    }
    ui.input_mut(|i| {
        if !reject_new_newlines && i.modifiers.shift {
            return false;
        }
        // Not short-circuited: both spellings of the press must leave the queue.
        i.consume_key(egui::Modifiers::NONE, Key::Enter)
            | i.consume_key(egui::Modifiers::SHIFT, Key::Enter)
    })
}

/// Stable Id for the per-frame "active block was clicked" flag.
///
/// Must be stable across all `ui` scopes — `ui.id()` differs depending on
/// `ui.horizontal/vertical/scope` nesting depth, so deriving the key from `ui.id()`
/// caused writes (from deeply nested blocks) and reads (from the outer
/// `session_dismiss_if_clicked_outside` scope) to land on different keys. Only one
/// rendered editor renders per frame, so a process-global Id is safe.
fn session_active_clicked_key(_ui: &Ui) -> egui::Id {
    egui::Id::new("ferrite_rendered_session_active_clicked")
}

fn note_session_active_clicked(
    ui: &mut Ui,
    block_ref: BlockRef,
    session: &RenderedEditSession,
    response: &Response,
) {
    if session.active == Some(block_ref) && response.clicked() {
        ui.memory_mut(|mem| {
            mem.data.insert_temp(session_active_clicked_key(ui), true);
        });
    }
}

/// Commit and close the active session block when the user clicks outside it.
///
/// Rect-based hit tests are unreliable — multiline TextEdit `response.rect` can extend
/// below the visible text and swallow clicks meant for blocks underneath. Instead we
/// track whether the active block received `response.clicked()` this frame.
fn session_dismiss_if_clicked_outside(
    ui: &mut Ui,
    session: &mut RenderedEditSession,
    source: &mut String,
    edit_state: &mut EditState,
) {
    if session.active.is_none() {
        return;
    }

    if !ui.input(|i| i.pointer.any_click()) {
        return;
    }

    if ui
        .memory(|mem| mem.data.get_temp::<bool>(session_active_clicked_key(ui)))
        .unwrap_or(false)
    {
        return;
    }

    let ctx = ui.ctx().clone();
    let mut commit = |block: BlockRef, state: &mut rendered_session::BlockEditState| {
        commit_session_block(&ctx, block, state, source, edit_state);
    };
    session.close_active_ui(ui, CommitPolicy::SaveIfDirty, &mut commit);
}

/// Ensure a formatted block has a session buffer seeded from raw source.
///
/// Called once per render before display/edit dispatch so the buffer is always ready
/// (e.g. on first paint, after `invalidate_buffers` from a source-epoch bump).
///
/// A buffer that is neither open nor dirty follows the source, as plain blocks do in
/// `render_session_plain_text_block`. Blocks are keyed by line, so once an edit above
/// adds or removes a line the buffer found here may belong to another paragraph;
/// painting it showed that paragraph's text, and editing it overwrote this one.
fn ensure_formatted_block_initialized(
    session: &mut RenderedEditSession,
    block_ref: BlockRef,
    cold_text: String,
) {
    let is_active = session.active == Some(block_ref);
    match session.blocks.get_mut(&block_ref) {
        Some(state) => {
            if !is_active && !state.dirty && !state.formatted_editing && state.text != cold_text {
                state.text = cold_text;
            }
        }
        // Cold seed, not a user edit: never dirty.
        None => {
            session.seed_block_text(block_ref, cold_text);
        }
    }
}

/// Session-backed raw-markdown TextEdit for formatted blocks (paragraphs / list items).
///
/// Renders the multiline TextEdit bound to `session.blocks[block_ref].text`, applies any
/// `PendingActivation` (focus + cursor), and handles Enter (commit + return to display),
/// Escape (discard + return to display), and lost_focus (commit). Caller is responsible
/// for parent layout (horizontal row, indent space).
fn render_session_formatted_edit_text(
    ui: &mut Ui,
    block_ref: BlockRef,
    session: &mut RenderedEditSession,
    source: &mut String,
    edit_state: &mut EditState,
    font_size: f32,
    font_family: egui::FontFamily,
    text_color: egui::Color32,
    leading: f32,
    editor_font: &EditorFont,
    reject_new_newlines: bool,
) -> (bool, Option<(usize, usize)>) {
    let preview_locked = crate::markdown::preview_locked_from_ui(ui);
    let widget_id = block_ref.widget_id(ui);

    // Before the TextEdit: left in the queue, plain Enter also became a line break
    // at the caret, which the commit below then wrote into the paragraph.
    let enter_pressed = take_block_commit_enter(ui, session, block_ref, reject_new_newlines);

    let ctx = ui.ctx().clone();
    let mut commit_block = |block: BlockRef, state: &mut rendered_session::BlockEditState| {
        commit_session_block(&ctx, block, state, source, edit_state);
    };

    let font_family_clone = font_family.clone();
    let leading_for_layout = leading;
    let mut layouter = move |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| {
        let text = buf.as_str();
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = wrap_width;
        job.append(
            text,
            leading_for_layout,
            egui::text::TextFormat {
                font_id: FontId::new(font_size, font_family_clone.clone()),
                color: text_color,
                ..Default::default()
            },
        );
        ui.fonts_mut(|f| f.layout_job(job))
    };

    let text_char_len = session
        .blocks
        .get(&block_ref)
        .map(|s| s.text.chars().count())
        .unwrap_or(0);
    let _ = queue_boundary_arrow_nav_if_needed(ui, widget_id, text_char_len);

    let mut text_before_edit = None;
    let mut output = {
        let block_state = session
            .blocks
            .get_mut(&block_ref)
            .expect("formatted block initialized above");
        if reject_new_newlines {
            text_before_edit = Some(block_state.text.clone());
        }
        TextEdit::multiline(&mut block_state.text)
            .id(widget_id)
            .font(FontId::new(font_size, font_family))
            .text_color(text_color)
            .frame(egui::Frame::NONE)
            .margin(egui::vec2(0.0, 0.0))
            .desired_width(ui.available_width())
            .desired_rows(1)
            .interactive(!preview_locked)
            .layouter(&mut layouter)
            .show(ui)
    };

    let response = output.response.clone();

    if let Some(activation) = session
        .blocks
        .get_mut(&block_ref)
        .and_then(|s| s.pending_activation.take())
    {
        if activation.request_focus {
            response.request_focus();
        }
        if let Some(pos) = activation.cursor_char_index {
            let ccursor = egui::text::CCursor::new(pos);
            output
                .state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::one(ccursor)));
            output.state.store(ui.ctx(), widget_id);
        }
    }

    let cursor_idx = egui::text_edit::TextEditState::load(ui.ctx(), widget_id)
        .and_then(|s| s.cursor.char_range())
        .map(|r| r.primary.index)
        .unwrap_or_else(|| output.cursor_range.map(|r| r.primary.index).unwrap_or(0));
    store_arrow_nav_row_cache(ui, widget_id, &output.galley, cursor_idx);

    if preview_locked {
        if let Some(state) = session.blocks.get_mut(&block_ref) {
            state.formatted_editing = false;
        }
    }

    if response.changed() && !preview_locked {
        let mut text = session
            .blocks
            .get(&block_ref)
            .map(|s| s.text.clone())
            .unwrap_or_default();
        if let Some(before) = &text_before_edit {
            text = strip_inserted_newlines(before, text);
        }
        session.on_text_changed(block_ref, text);
    }

    let has_focus_now = response.has_focus();
    let escape_pressed = has_focus_now && ui.input(|i| i.key_pressed(Key::Escape));

    if enter_pressed {
        log::trace!(
            "session formatted: enter -> commit + display {:?}",
            block_ref
        );
        session.close_active_ui(ui, CommitPolicy::SaveIfDirty, &mut commit_block);
        handoff_arrow_nav_after_edit_exit(ui, block_ref);
    } else if escape_pressed {
        log::trace!(
            "session formatted: escape -> discard + display {:?}",
            block_ref
        );
        let mut reload = |blk: BlockRef, state: &mut rendered_session::BlockEditState| {
            reload_formatted_block_from_source(blk, state, source, edit_state);
        };
        session.discard_active(&mut reload);
        // `discard_active` does not clear `active` or surrender focus.
        session.active = None;
        block_ref.surrender_focus(ui);
        handoff_arrow_nav_after_edit_exit(ui, block_ref);
    } else if session.active == Some(block_ref) && response.lost_focus() {
        session.close_active_ui(ui, CommitPolicy::SaveIfDirty, &mut commit_block);
        // Remember sel only — do not request_focus (user may have clicked Raw/Find).
        remember_arrow_nav_sel(ui, block_ref);
    } else if session.active != Some(block_ref) && response.has_focus() {
        // Focus arrived by Tab cycling or focus_id replay — record as active.
        session_switch_to_ui(
            ui,
            session,
            block_ref,
            PendingActivation {
                cursor_char_index: None,
                request_focus: false,
            },
            source,
            edit_state,
        );
    }

    note_session_active_clicked(ui, block_ref, session, &response);

    let _ = editor_font;

    let has_focus = response.has_focus();
    let selection = if has_focus {
        output.cursor_range.map(|range| {
            let primary = range.primary.index;
            let secondary = range.secondary.index;
            if primary < secondary {
                (primary, secondary)
            } else {
                (secondary, primary)
            }
        })
    } else {
        None
    };
    (has_focus, selection)
}

/// Activate a formatted block from a display-area click: switch session, queue cursor.
///
/// Uses the [`FormattedBlockLayout`](crate::markdown::rendered_session::FormattedBlockLayout)
/// stored during paint so hit-testing runs on the same galley as the painted display.
fn reset_session_block_if_locked(
    ui: &Ui,
    session: &mut RenderedEditSession,
    block_ref: BlockRef,
    source_text: &str,
) {
    if !crate::markdown::preview_locked_from_ui(ui) {
        return;
    }
    if let Some(state) = session.blocks.get_mut(&block_ref) {
        state.text = source_text.to_string();
        state.dirty = false;
        state.formatted_editing = false;
        state.source_rows = None;
    }
}

/// Link rects for a painted formatted block. `Opened` consumes the click.
struct FormattedLinkPointer {
    opened: bool,
    hovering_link: bool,
}

fn formatted_link_pointer(
    ui: &mut Ui,
    session: &RenderedEditSession,
    block_ref: BlockRef,
    display_rect: egui::Rect,
    raw_text: &str,
    font_size: f32,
    editor_font: &EditorFont,
    text_color: Color32,
    link_color: Color32,
    code_bg: Color32,
) -> FormattedLinkPointer {
    let Some(layout) = rendered_session::layout_for_formatted_click(
        ui,
        session,
        block_ref,
        rendered_session::FormattedBlockLayoutParams {
            raw_text,
            font_size,
            editor_font,
            text_color,
            link_color,
            code_bg,
        },
    ) else {
        return FormattedLinkPointer {
            opened: false,
            hovering_link: false,
        };
    };
    let hits = layout.screen_link_hits(display_rect.min);
    ui.memory_mut(|mem| {
        mem.data.insert_temp(formatted_link_hits_id(), hits.clone());
    });
    let hovering_link = pointer_over_screen_link(ui, &hits);
    let opened = take_open_link_click(ui, &hits);
    if hovering_link {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    FormattedLinkPointer {
        opened,
        hovering_link,
    }
}

fn enter_formatted_edit_on_display_click(
    ui: &mut Ui,
    block_ref: BlockRef,
    session: &mut RenderedEditSession,
    source: &mut String,
    edit_state: &mut EditState,
    display_rect: egui::Rect,
    leading_indent: f32,
    raw_text: &str,
    font_size: f32,
    editor_font: &EditorFont,
    text_color: Color32,
    link_color: Color32,
    code_bg: Color32,
) {
    if crate::markdown::preview_locked_from_ui(ui) {
        // Edits stay gated, and a locked preview keeps no block cursor to anchor.
        return;
    }

    // Bail if a link widget consumed this click first.
    let link_consumed = ui.memory(|mem| {
        mem.data
            .get_temp::<bool>(egui::Id::new("link_click_consumed_this_frame"))
            .unwrap_or(false)
    });
    if link_consumed {
        return;
    }

    let Some(layout) = rendered_session::layout_for_formatted_click(
        ui,
        session,
        block_ref,
        rendered_session::FormattedBlockLayoutParams {
            raw_text,
            font_size,
            editor_font,
            text_color,
            link_color,
            code_bg,
        },
    ) else {
        log::warn!(
            "formatted display click without layout_wrap_width for {:?}",
            block_ref
        );
        return;
    };

    let cursor_pos = ui
        .ctx()
        .input(|i| i.pointer.interact_pos())
        .map(|click_pos| layout.raw_cursor_at(click_pos, display_rect, leading_indent));

    session_switch_to_ui(
        ui,
        session,
        block_ref,
        PendingActivation {
            cursor_char_index: cursor_pos,
            request_focus: true,
        },
        source,
        edit_state,
    );
    if let Some(state) = session.blocks.get_mut(&block_ref) {
        state.formatted_editing = true;
    }
    // The display widget that received the click is not the active block's TextEdit
    // (the TextEdit only renders next frame), so `note_session_active_clicked` is
    // never reached for it. Mark the click here so the end-of-frame
    // `session_dismiss_if_clicked_outside` does not immediately close the block we
    // just switched into edit mode.
    mark_session_active_clicked_if_clicked(ui);
    log::trace!(
        "session formatted: display click -> edit {:?} cursor={:?}",
        block_ref,
        cursor_pos
    );
}

/// Session-backed multiline TextEdit for plain paragraphs and simple list items.
fn render_session_plain_text_block(
    ui: &mut Ui,
    block_ref: BlockRef,
    session: &mut RenderedEditSession,
    source: &mut String,
    edit_state: &mut EditState,
    _end_line: usize,
    cold_text: String,
    font_size: f32,
    font_family: egui::FontFamily,
    text_color: egui::Color32,
    leading: f32,
    editor_font: &EditorFont,
    reject_new_newlines: bool,
) -> (bool, Option<(usize, usize)>) {
    if !session.seed_block_text(block_ref, cold_text.clone()) && session.active != Some(block_ref) {
        if let Some(state) = session.blocks.get_mut(&block_ref) {
            if !state.dirty && state.text != cold_text {
                state.text = cold_text.clone();
            }
        }
    }
    reset_session_block_if_locked(ui, session, block_ref, &cold_text);

    let preview_locked = crate::markdown::preview_locked_from_ui(ui);
    let widget_id = block_ref.widget_id(ui);

    let enter_pressed = take_block_commit_enter(ui, session, block_ref, reject_new_newlines);

    let text_char_len = session
        .blocks
        .get(&block_ref)
        .map(|s| s.text.chars().count())
        .unwrap_or(0);
    let _ = queue_boundary_arrow_nav_if_needed(ui, widget_id, text_char_len);

    let font_family_clone = font_family.clone();
    let mut layouter = move |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| {
        let text = buf.as_str();
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = wrap_width;
        job.append(
            text,
            leading,
            egui::text::TextFormat {
                font_id: FontId::new(font_size, font_family_clone.clone()),
                color: text_color,
                ..Default::default()
            },
        );
        ui.fonts_mut(|f| f.layout_job(job))
    };

    let mut text_before_edit = None;
    let mut output = {
        let block_state = session
            .blocks
            .get_mut(&block_ref)
            .expect("session block initialized above");
        if reject_new_newlines {
            text_before_edit = Some(block_state.text.clone());
        }
        TextEdit::multiline(&mut block_state.text)
            .id(widget_id)
            .font(FontId::new(font_size, font_family))
            .text_color(text_color)
            .frame(egui::Frame::NONE)
            .margin(egui::vec2(0.0, 0.0))
            .desired_width(ui.available_width())
            .desired_rows(1)
            .interactive(!preview_locked)
            .layouter(&mut layouter)
            .show(ui)
    };

    let response = &output.response;
    let buffer_snapshot = session
        .blocks
        .get(&block_ref)
        .map(|s| s.text.clone())
        .unwrap_or_default();

    if response.has_focus() {
        if session.active != Some(block_ref) {
            session_switch_to_ui(
                ui,
                session,
                block_ref,
                PendingActivation {
                    cursor_char_index: None,
                    request_focus: false,
                },
                source,
                edit_state,
            );
        }
    } else if session.active.is_some_and(|a| a != block_ref)
        && (response.clicked() || (response.hovered() && ui.input(|i| i.pointer.primary_pressed())))
    {
        let cursor_idx =
            heading_click_cursor(ui, response, &buffer_snapshot, font_size, editor_font);
        session_switch_to_ui(
            ui,
            session,
            block_ref,
            PendingActivation {
                cursor_char_index: cursor_idx,
                request_focus: true,
            },
            source,
            edit_state,
        );
        response.request_focus();
    }

    if let Some(activation) = session
        .blocks
        .get_mut(&block_ref)
        .and_then(|s| s.pending_activation.take())
    {
        if activation.request_focus {
            response.request_focus();
        }
        if let Some(pos) = activation.cursor_char_index {
            let ccursor = egui::text::CCursor::new(pos);
            output
                .state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::one(ccursor)));
            output.state.store(ui.ctx(), widget_id);
        }
    }

    let cursor_idx = egui::text_edit::TextEditState::load(ui.ctx(), widget_id)
        .and_then(|s| s.cursor.char_range())
        .map(|r| r.primary.index)
        .unwrap_or_else(|| output.cursor_range.map(|r| r.primary.index).unwrap_or(0));
    store_arrow_nav_row_cache(ui, widget_id, &output.galley, cursor_idx);

    if response.changed() && !preview_locked {
        let mut text = session
            .blocks
            .get(&block_ref)
            .map(|s| s.text.clone())
            .unwrap_or_default();
        if let Some(before) = &text_before_edit {
            text = strip_inserted_newlines(before, text);
        }
        session.on_text_changed(block_ref, text);
    }

    let ctx = ui.ctx().clone();
    let mut commit_block = |block: BlockRef, state: &mut rendered_session::BlockEditState| {
        commit_session_block(&ctx, block, state, source, edit_state);
    };

    let has_focus_now = response.has_focus();
    let escape_pressed = has_focus_now && ui.input(|i| i.key_pressed(Key::Escape));

    if enter_pressed {
        log::trace!("session plain: enter -> commit + display {:?}", block_ref);
        session.close_active_ui(ui, CommitPolicy::SaveIfDirty, &mut commit_block);
        handoff_arrow_nav_after_edit_exit(ui, block_ref);
    } else if escape_pressed {
        log::trace!("session plain: escape -> discard + display {:?}", block_ref);
        let mut reload = |blk: BlockRef, state: &mut rendered_session::BlockEditState| {
            reload_plain_block_from_source(blk, state, source, edit_state);
        };
        session.discard_active(&mut reload);
        session.active = None;
        block_ref.surrender_focus(ui);
        handoff_arrow_nav_after_edit_exit(ui, block_ref);
    } else if session.active == Some(block_ref) && response.lost_focus() {
        session.close_active_ui(ui, CommitPolicy::SaveIfDirty, &mut commit_block);
        remember_arrow_nav_sel(ui, block_ref);
    } else if session.active != Some(block_ref) && response.has_focus() {
        session_switch_to_ui(
            ui,
            session,
            block_ref,
            PendingActivation {
                cursor_char_index: None,
                request_focus: false,
            },
            source,
            edit_state,
        );
    }

    note_session_active_clicked(ui, block_ref, session, response);

    let has_focus = response.has_focus();
    let selection = if has_focus {
        output.cursor_range.map(|range| {
            let primary = range.primary.index;
            let secondary = range.secondary.index;
            if primary < secondary {
                (primary, secondary)
            } else {
                (secondary, primary)
            }
        })
    } else {
        None
    };

    (has_focus, selection)
}

fn heading_click_cursor(
    ui: &Ui,
    response: &Response,
    text: &str,
    font_size: f32,
    editor_font: &EditorFont,
) -> Option<usize> {
    let click_pos = ui.ctx().input(|i| i.pointer.interact_pos())?;
    Some(
        compute_displayed_cursor_index(
            ui,
            text,
            click_pos,
            response.rect,
            font_size,
            editor_font,
            0.0,
        )
        .min(text.chars().count()),
    )
}

/// Render a heading as an editable widget (session-backed; `structural` selects widget id path).
fn render_heading(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    colors: &EditorColors,
    base_font_size: f32,
    editor_font: &EditorFont,
    level: HeadingLevel,
    header_spacing: HeaderSpacing,
    structural: bool,
) {
    let source_text = crate::markdown::parser::heading_plain_text(node);
    let node_id = edit_state.add_node(source_text.clone(), node.start_line, node.end_line);
    let block_ref = BlockRef::Heading {
        line: node.start_line,
        structural,
    };

    let font_size = match level {
        HeadingLevel::H1 => base_font_size * 1.8,
        HeadingLevel::H2 => base_font_size * 1.5,
        HeadingLevel::H3 => base_font_size * 1.3,
        HeadingLevel::H4 => base_font_size * 1.15,
        HeadingLevel::H5 => base_font_size * 1.05,
        HeadingLevel::H6 => base_font_size,
    };

    let font_family = fonts::get_styled_font_family(true, false, editor_font);
    let (top_margin, bottom_margin) = header_margins(header_spacing, level);
    ui.add_space(top_margin);

    let widget_id = block_ref.widget_id(ui);
    // Cold seed, not a user edit: must not be dirty (QA ISS-65 / ISS-68).
    session.seed_block_text(block_ref, source_text.clone());
    reset_session_block_if_locked(ui, session, block_ref, &source_text);

    if node_contains_math(node) {
        let locked = crate::markdown::preview_locked_from_ui(ui);
        let active = session.active == Some(block_ref);
        let focused = ui.memory(|mem| mem.has_focus(widget_id));
        if locked || (!active && !focused) {
            let available_width = ui.available_width();
            let display = ui.horizontal(|ui| {
                ui.set_max_width(available_width);
                ui.add_space(4.0);
                let mut heading_colors = colors.clone();
                heading_colors.text = colors.heading;
                render_inline_content(
                    ui,
                    node,
                    source,
                    edit_state,
                    &heading_colors,
                    font_size,
                    editor_font,
                    0,
                );
            });
            let sense = ui.interact(
                display.response.rect,
                widget_id.with("math_display"),
                egui::Sense::click(),
            );
            if sense.clicked() && !locked {
                session_switch_to_ui(
                    ui,
                    session,
                    block_ref,
                    PendingActivation {
                        cursor_char_index: Some(0),
                        request_focus: true,
                    },
                    source,
                    edit_state,
                );
                mark_session_active_clicked_if_clicked(ui);
            }
            if bottom_margin > 0.0 {
                ui.add_space(bottom_margin);
            }
            return;
        }
    }

    if paragraph_needs_ast_inline_widgets(node) {
        let available_width = ui.available_width();
        ui.horizontal(|ui| {
            ui.set_max_width(available_width);
            ui.add_space(4.0);
            let mut heading_colors = colors.clone();
            heading_colors.text = colors.heading;
            render_inline_content(
                ui,
                node,
                source,
                edit_state,
                &heading_colors,
                font_size,
                editor_font,
                0,
            );
        });
        if bottom_margin > 0.0 {
            ui.add_space(bottom_margin);
        }
        return;
    }

    let preview_locked = crate::markdown::preview_locked_from_ui(ui);
    let available_width = ui.available_width();
    let (has_focus, selection) = ui
        .horizontal(|ui| {
            ui.set_max_width(available_width);
            ui.add_space(4.0);

            let text_char_len = session
                .blocks
                .get(&block_ref)
                .map(|s| s.text.chars().count())
                .unwrap_or(0);
            let _ = queue_boundary_arrow_nav_if_needed(ui, widget_id, text_char_len);

            let mut output = {
                let block_state = session
                    .blocks
                    .get_mut(&block_ref)
                    .expect("heading block initialized above");
                TextEdit::singleline(&mut block_state.text)
                    .id(widget_id)
                    .font(FontId::new(font_size, font_family))
                    .text_color(colors.heading)
                    .frame(egui::Frame::NONE)
                    .margin(egui::vec2(0.0, 0.0))
                    .desired_width(ui.available_width())
                    .interactive(!preview_locked)
                    .show(ui)
            };

            let response = &output.response;
            let buffer_snapshot = session
                .blocks
                .get(&block_ref)
                .map(|s| s.text.clone())
                .unwrap_or_default();

            if response.has_focus() {
                if session.active != Some(block_ref) {
                    session_switch_to_ui(
                        ui,
                        session,
                        block_ref,
                        PendingActivation {
                            cursor_char_index: None,
                            request_focus: false,
                        },
                        source,
                        edit_state,
                    );
                }
            } else if session.active.is_some_and(|a| a != block_ref)
                && (response.clicked()
                    || (response.hovered() && ui.input(|i| i.pointer.primary_pressed())))
            {
                let cursor_idx =
                    heading_click_cursor(ui, response, &buffer_snapshot, font_size, editor_font);
                session_switch_to_ui(
                    ui,
                    session,
                    block_ref,
                    PendingActivation {
                        cursor_char_index: cursor_idx,
                        request_focus: true,
                    },
                    source,
                    edit_state,
                );
                response.request_focus();
            }

            if let Some(activation) = session
                .blocks
                .get_mut(&block_ref)
                .and_then(|s| s.pending_activation.take())
            {
                if activation.request_focus {
                    response.request_focus();
                }
                if let Some(pos) = activation.cursor_char_index {
                    let ccursor = egui::text::CCursor::new(pos);
                    output
                        .state
                        .cursor
                        .set_char_range(Some(egui::text::CCursorRange::one(ccursor)));
                    output.state.store(ui.ctx(), widget_id);
                }
            }

            let cursor_idx = egui::text_edit::TextEditState::load(ui.ctx(), widget_id)
                .and_then(|s| s.cursor.char_range())
                .map(|r| r.primary.index)
                .unwrap_or_else(|| output.cursor_range.map(|r| r.primary.index).unwrap_or(0));
            store_arrow_nav_row_cache(ui, widget_id, &output.galley, cursor_idx);

            if response.changed() && !preview_locked {
                if let Some(text) = session.blocks.get(&block_ref).map(|s| s.text.clone()) {
                    session.on_text_changed(block_ref, text);
                }
            }

            let ctx = ui.ctx().clone();
            let mut commit_heading =
                |block: BlockRef, state: &mut rendered_session::BlockEditState| {
                    commit_session_block(&ctx, block, state, source, edit_state);
                };

            if session.active == Some(block_ref) && response.lost_focus() {
                session.close_active_ui(ui, CommitPolicy::SaveIfDirty, &mut commit_heading);
                remember_arrow_nav_sel(ui, block_ref);
            }

            note_session_active_clicked(ui, block_ref, session, response);

            let has_focus = response.has_focus();
            let selection = if has_focus {
                output.cursor_range.map(|range| {
                    let primary = range.primary.index;
                    let secondary = range.secondary.index;
                    if primary < secondary {
                        (primary, secondary)
                    } else {
                        (secondary, primary)
                    }
                })
            } else {
                None
            };

            (has_focus, selection)
        })
        .inner;

    if has_focus {
        edit_state.set_focus(node_id, selection);
    }
    if bottom_margin > 0.0 {
        ui.add_space(bottom_margin);
    }
}

/// Whether a paragraph contains inline nodes that must be rendered from the AST
/// (widgets / textures) rather than the formatted LayoutJob display path.
///
/// Images are included because `paint_formatted_block_display` uses
/// `parse_inline_markdown`, which only shows the table-cell fallback
/// (icon + alt) and never calls [`render_image`].
fn paragraph_needs_ast_inline_widgets(node: &MarkdownNode) -> bool {
    node.children.iter().any(|c| {
        matches!(
            c.node_type,
            MarkdownNodeType::Kbd
                | MarkdownNodeType::Superscript
                | MarkdownNodeType::Subscript
                | MarkdownNodeType::LineBreak
                | MarkdownNodeType::HtmlInline(_)
                | MarkdownNodeType::Image { .. }
        )
    })
}

#[cfg(test)]
fn paragraph_has_image_for_test(node: &MarkdownNode) -> bool {
    node.children
        .iter()
        .any(|c| matches!(c.node_type, MarkdownNodeType::Image { .. }))
}

/// Source slice still contains encoded entities (plain session path would paint them raw).
fn source_slice_has_html_entities(source: &str, start_line: usize, end_line: usize) -> bool {
    let slice = extract_paragraph_content(source, start_line, end_line);
    crate::markdown::html_entities::contains_html_entities(&slice)
}

fn node_contains_math(node: &MarkdownNode) -> bool {
    match &node.node_type {
        MarkdownNodeType::Math { .. } => true,
        _ => node.children.iter().any(node_contains_math),
    }
}

fn node_has_inline_math(node: &MarkdownNode) -> bool {
    match &node.node_type {
        MarkdownNodeType::Math { display: false, .. } => true,
        MarkdownNodeType::Math { display: true, .. } => false,
        _ => node.children.iter().any(node_has_inline_math),
    }
}

fn render_math_enabled(ui: &Ui) -> bool {
    ui.ctx().data(|data| {
        data.get_temp::<bool>(crate::markdown::math::render_math_temp_id())
            .unwrap_or(true)
    })
}

/// Click-to-edit for a paragraph or list item that contains math.
/// Display paints the AST (textures). Edit shows the source, dollars included.
fn render_math_formatted_session(
    ui: &mut Ui,
    block_ref: BlockRef,
    cold_text: String,
    paint_node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent: f32,
    indent_level: usize,
    cjk_indent: f32,
    reject_new_newlines: bool,
) {
    ensure_formatted_block_initialized(session, block_ref, cold_text.clone());
    reset_session_block_if_locked(ui, session, block_ref, &cold_text);
    let editing = session
        .blocks
        .get(&block_ref)
        .map(|state| state.formatted_editing)
        .unwrap_or(false);
    let node_id = edit_state.add_node(cold_text, paint_node.start_line, paint_node.end_line);
    let font_family = fonts::get_styled_font_family(false, false, editor_font);
    let available_width = ui.available_width();

    if editing {
        let (has_focus, selection) = ui
            .horizontal(|ui| {
                ui.set_max_width(available_width);
                if indent > 0.0 {
                    ui.add_space(indent);
                }
                render_session_formatted_edit_text(
                    ui,
                    block_ref,
                    session,
                    source,
                    edit_state,
                    font_size,
                    font_family,
                    colors.text,
                    cjk_indent,
                    editor_font,
                    reject_new_newlines,
                )
            })
            .inner;
        if has_focus {
            edit_state.set_focus(node_id, selection);
        }
        return;
    }

    let display = ui.horizontal(|ui| {
        ui.set_max_width(available_width);
        if indent > 0.0 {
            ui.add_space(indent);
        }
        if cjk_indent > 0.0 {
            ui.add_space(cjk_indent);
        }
        render_inline_content(
            ui,
            paint_node,
            source,
            edit_state,
            colors,
            font_size,
            editor_font,
            indent_level,
        );
    });
    let sense_id = block_ref.widget_id(ui).with("math_display");
    let sense = ui.interact(display.response.rect, sense_id, egui::Sense::click());
    let link_consumed = ui.memory(|mem| {
        mem.data
            .get_temp::<bool>(egui::Id::new("link_click_consumed_this_frame"))
            .unwrap_or(false)
    });
    if sense.clicked() && !link_consumed {
        enter_math_edit(ui, block_ref, session, source, edit_state);
    }
    if sense.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
    }
}

fn enter_math_edit(
    ui: &mut Ui,
    block_ref: BlockRef,
    session: &mut RenderedEditSession,
    source: &mut String,
    edit_state: &mut EditState,
) {
    if crate::markdown::preview_locked_from_ui(ui) {
        return;
    }
    session_switch_to_ui(
        ui,
        session,
        block_ref,
        PendingActivation {
            cursor_char_index: Some(0),
            request_focus: true,
        },
        source,
        edit_state,
    );
    if let Some(state) = session.blocks.get_mut(&block_ref) {
        state.formatted_editing = true;
    }
    mark_session_active_clicked_if_clicked(ui);
}

fn render_paragraph_with_structural_keys(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    structural_state: &mut StructuralEditState,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
    paragraph_indent: ParagraphIndent,
) {
    if node_contains_math(node) {
        let cjk_indent = if indent_level == 0 {
            paragraph_indent.to_pixels(font_size).unwrap_or(0.0)
        } else {
            0.0
        };
        let cold_text = extract_paragraph_content(source, node.start_line, node.end_line);
        render_math_formatted_session(
            ui,
            BlockRef::FormattedParagraph {
                line: node.start_line,
                structural: true,
            },
            cold_text,
            node,
            source,
            edit_state,
            session,
            colors,
            font_size,
            editor_font,
            4.0 + indent_level as f32 * 20.0,
            indent_level,
            cjk_indent,
            false,
        );
        return;
    }
    if paragraph_needs_ast_inline_widgets(node) {
        let available_width = ui.available_width();
        ui.horizontal(|ui| {
            ui.set_max_width(available_width);
            render_inline_content(
                ui,
                node,
                source,
                edit_state,
                colors,
                font_size,
                editor_font,
                indent_level,
            );
        });
        return;
    }

    // Check if paragraph contains special inline elements (links, formatting)
    let has_inline_elements = node.children.iter().any(|c| {
        matches!(
            c.node_type,
            MarkdownNodeType::Link { .. }
                | MarkdownNodeType::Wikilink { .. }
                | MarkdownNodeType::Strong
                | MarkdownNodeType::Emphasis
                | MarkdownNodeType::Strikethrough
                | MarkdownNodeType::Code(_)
        )
    });
    // Entity-only prose becomes Text at parse time, so it would otherwise take the
    // plain source-backed TextEdit path and show raw `&amp;` — treat as formatted
    // so display goes through the inline layouter (which decodes entities).
    let has_html_entities = source_slice_has_html_entities(source, node.start_line, node.end_line);

    let font_family = fonts::get_styled_font_family(false, false, editor_font);

    // Calculate CJK paragraph indentation (only for top-level paragraphs)
    let cjk_indent = if indent_level == 0 {
        paragraph_indent.to_pixels(font_size).unwrap_or(0.0)
    } else {
        0.0
    };

    if has_inline_elements || has_html_entities {
        // Formatted paragraphs (structural): session-backed click-to-edit.
        // Structural Enter (paragraph split) remains disabled; mirrored from prior code.
        let _ = structural_state;
        let block_ref = BlockRef::FormattedParagraph {
            line: node.start_line,
            structural: true,
        };
        let cold_text = extract_paragraph_content(source, node.start_line, node.end_line);
        let node_id = edit_state.add_node(cold_text.clone(), node.start_line, node.end_line);
        ensure_formatted_block_initialized(session, block_ref, cold_text);

        let editing = session
            .blocks
            .get(&block_ref)
            .map(|s| s.formatted_editing)
            .unwrap_or(false);
        let base_indent = 4.0 + indent_level as f32 * 20.0;
        let available_width = ui.available_width();

        if editing {
            let (has_focus, selection) = ui
                .horizontal(|ui| {
                    ui.set_max_width(available_width);
                    ui.add_space(base_indent);
                    render_session_formatted_edit_text(
                        ui,
                        block_ref,
                        session,
                        source,
                        edit_state,
                        font_size,
                        font_family.clone(),
                        colors.text,
                        cjk_indent,
                        editor_font,
                        false,
                    )
                })
                .inner;
            if has_focus {
                edit_state.set_focus(node_id, selection);
            }
        } else {
            let raw_display = session
                .blocks
                .get(&block_ref)
                .map(|s| s.text.clone())
                .unwrap_or_default();
            let display_response = ui
                .horizontal(|ui| {
                    ui.set_max_width(available_width);
                    ui.add_space(base_indent);

                    if cjk_indent > 0.0 {
                        ui.add_space(cjk_indent);
                    }
                    let wrap_w = ui.available_width();
                    with_block_align_widget(ui, |ui| {
                        rendered_session::paint_formatted_block_display(
                            ui,
                            session,
                            block_ref,
                            &raw_display,
                            font_size,
                            editor_font,
                            colors.text,
                            colors.link,
                            colors.code_bg,
                            wrap_w,
                        )
                    })
                })
                .inner;

            let sense_id = block_ref.widget_id(ui).with("display_sense");
            let sense_response = ui.interact(display_response.rect, sense_id, egui::Sense::click());

            let link_pointer = formatted_link_pointer(
                ui,
                session,
                block_ref,
                display_response.rect,
                &raw_display,
                font_size,
                editor_font,
                colors.text,
                colors.link,
                colors.code_bg,
            );
            if sense_response.clicked() && !link_pointer.opened {
                enter_formatted_edit_on_display_click(
                    ui,
                    block_ref,
                    session,
                    source,
                    edit_state,
                    display_response.rect,
                    0.0,
                    &raw_display,
                    font_size,
                    editor_font,
                    colors.text,
                    colors.link,
                    colors.code_bg,
                );
            }
            if sense_response.hovered() && !link_pointer.hovering_link {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
            }
        }
    } else {
        // Simple text-only paragraph — session-backed buffer (preserves trailing spaces via extract).
        let text = node.text_content();
        let node_id = edit_state.add_node(text.clone(), node.start_line, node.end_line);
        let block_ref = BlockRef::Paragraph {
            line: node.start_line,
        };
        let source_text = extract_paragraph_content(source, node.start_line, node.end_line);

        let available_width = ui.available_width();
        let (has_focus, selection) = ui
            .horizontal(|ui| {
                ui.set_max_width(available_width);
                ui.add_space(4.0 + indent_level as f32 * 20.0);

                let _ = structural_state;
                render_session_plain_text_block(
                    ui,
                    block_ref,
                    session,
                    source,
                    edit_state,
                    node.end_line,
                    source_text,
                    font_size,
                    font_family.clone(),
                    colors.text,
                    cjk_indent,
                    editor_font,
                    false,
                )
            })
            .inner;

        if has_focus {
            edit_state.set_focus(node_id, selection);
        }
    }
}

/// Render a blockquote with structural key support for children.
fn render_blockquote_with_structural_keys(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    structural_state: &mut StructuralEditState,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
    paragraph_indent: ParagraphIndent,
    header_spacing: HeaderSpacing,
) {
    // Base left indent to align with paragraphs and headers
    const BASE_INDENT: f32 = 4.0;
    const BORDER_WIDTH: f32 = 4.0;
    const BORDER_GAP: f32 = 8.0;

    let available_width = ui.available_width();
    let group_response = ui.horizontal(|ui| {
        ui.set_max_width(available_width);
        ui.add_space(BASE_INDENT + BORDER_WIDTH + BORDER_GAP);

        ui.vertical(|ui| {
            for child in &node.children {
                render_node_with_structural_keys(
                    ui,
                    child,
                    source,
                    edit_state,
                    session,
                    structural_state,
                    colors,
                    font_size,
                    editor_font,
                    indent_level + 1,
                    None,
                    None,
                    paragraph_indent,
                    header_spacing,
                );
            }
        });
    });

    // Paint the quote border using the actual rendered content height
    let rect = group_response.response.rect;
    let border_rect = egui::Rect::from_min_size(
        egui::pos2(rect.min.x + BASE_INDENT, rect.min.y),
        Vec2::new(BORDER_WIDTH, rect.height()),
    );
    ui.painter()
        .rect_filled(border_rect, 0.0, colors.quote_border);
}

/// Collapse/expand chevrons for callout title rows (Unicode escapes avoid source encoding issues).
const CALLOUT_ARROW_COLLAPSED: &str = "\u{25B6}"; // ▶
const CALLOUT_ARROW_EXPANDED: &str = "\u{25BC}"; // ▼

/// Paint the callout background wash and left accent bar.
///
/// Uses the scroll/content rect for height so the fill does not bleed over
/// subsequent blocks when the outer horizontal layout claims extra vertical space.
fn paint_callout_chrome(
    group_rect: egui::Rect,
    content_rect: egui::Rect,
    base_indent: f32,
    border_width: f32,
    border_color: Color32,
    bg_color: Color32,
    painter: &egui::Painter,
) {
    let paint_rect = if content_rect.is_positive() {
        egui::Rect::from_min_max(
            egui::pos2(group_rect.min.x + base_indent, content_rect.min.y),
            egui::pos2(group_rect.max.x, content_rect.max.y),
        )
    } else {
        egui::Rect::from_min_size(
            egui::pos2(group_rect.min.x + base_indent, group_rect.min.y),
            Vec2::new(group_rect.width() - base_indent, group_rect.height()),
        )
    };

    painter.rect_filled(paint_rect, 4.0, bg_color);

    let border_rect = egui::Rect::from_min_size(
        egui::pos2(group_rect.min.x + base_indent, paint_rect.min.y),
        Vec2::new(border_width, paint_rect.height()),
    );
    painter.rect_filled(border_rect, 2.0, border_color);
}

/// Get the color scheme for a callout type.
/// Returns (border_color, background_color, icon_color) for both dark and light themes.
fn callout_colors(callout_type: CalloutType, is_dark: bool) -> (Color32, Color32, Color32) {
    // Background uses from_rgba_unmultiplied for correct subtle tinting.
    // Alpha ~25 out of 255 gives a gentle wash behind the content.
    match callout_type {
        CalloutType::Note => {
            if is_dark {
                (
                    Color32::from_rgb(56, 132, 244),                   // border
                    Color32::from_rgba_unmultiplied(56, 132, 244, 25), // bg
                    Color32::from_rgb(88, 166, 255),                   // icon/title
                )
            } else {
                (
                    Color32::from_rgb(9, 105, 218),
                    Color32::from_rgba_unmultiplied(9, 105, 218, 20),
                    Color32::from_rgb(9, 105, 218),
                )
            }
        }
        CalloutType::Tip => {
            if is_dark {
                (
                    Color32::from_rgb(63, 185, 80),
                    Color32::from_rgba_unmultiplied(63, 185, 80, 25),
                    Color32::from_rgb(63, 185, 80),
                )
            } else {
                (
                    Color32::from_rgb(26, 127, 55),
                    Color32::from_rgba_unmultiplied(26, 127, 55, 20),
                    Color32::from_rgb(26, 127, 55),
                )
            }
        }
        CalloutType::Warning => {
            if is_dark {
                (
                    Color32::from_rgb(210, 153, 34),
                    Color32::from_rgba_unmultiplied(210, 153, 34, 25),
                    Color32::from_rgb(210, 153, 34),
                )
            } else {
                (
                    Color32::from_rgb(154, 103, 0),
                    Color32::from_rgba_unmultiplied(154, 103, 0, 20),
                    Color32::from_rgb(154, 103, 0),
                )
            }
        }
        CalloutType::Caution => {
            if is_dark {
                (
                    Color32::from_rgb(218, 190, 36),
                    Color32::from_rgba_unmultiplied(218, 190, 36, 25),
                    Color32::from_rgb(218, 190, 36),
                )
            } else {
                (
                    Color32::from_rgb(155, 130, 10),
                    Color32::from_rgba_unmultiplied(155, 130, 10, 20),
                    Color32::from_rgb(155, 130, 10),
                )
            }
        }
        CalloutType::Important => {
            if is_dark {
                (
                    Color32::from_rgb(219, 97, 109),
                    Color32::from_rgba_unmultiplied(219, 97, 109, 25),
                    Color32::from_rgb(219, 97, 109),
                )
            } else {
                (
                    Color32::from_rgb(191, 57, 67),
                    Color32::from_rgba_unmultiplied(191, 57, 67, 20),
                    Color32::from_rgb(191, 57, 67),
                )
            }
        }
    }
}

/// Render a callout (GitHub-style admonition) with structural key support.
fn render_callout_with_structural_keys(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    structural_state: &mut StructuralEditState,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
    paragraph_indent: ParagraphIndent,
    header_spacing: HeaderSpacing,
    callout_type: CalloutType,
    custom_title: Option<&str>,
    default_collapsed: bool,
) {
    const BASE_INDENT: f32 = 4.0;
    const BORDER_WIDTH: f32 = 4.0;
    const BORDER_GAP: f32 = 8.0;

    let is_dark = colors.background.r() < 128;
    let (border_color, bg_color, title_color) = callout_colors(callout_type, is_dark);

    // Scope all child widget IDs under a unique ID to prevent collisions
    // between multiple callouts. Using (start_line, end_line) for uniqueness.
    let scope_id = ("callout_struct", node.start_line, node.end_line);

    let mut content_paint_rect = egui::Rect::NOTHING;
    let group_response = ui.push_id(scope_id, |ui| {
        let callout_id = ui.make_persistent_id("collapsed");
        let is_collapsed = ui.data_mut(|d| *d.get_persisted_mut_or(callout_id, default_collapsed));

        let title_text = custom_title.unwrap_or(callout_type.display_name());
        let icon = callout_type.icon();

        let available_width = ui.available_width();
        let inner = ui.horizontal(|ui| {
            ui.set_max_width(available_width);
            ui.add_space(BASE_INDENT + BORDER_WIDTH + BORDER_GAP);

            // See issue #129: auto_shrink y must be true so this horizontal
            // scroll area shrinks to fit its content vertically.
            let scroll_out = egui::ScrollArea::horizontal()
                .id_salt("scroll")
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        let title_row = ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(icon)
                                    .color(title_color)
                                    .font(FontId::proportional(font_size)),
                            );

                            let arrow = if is_collapsed {
                                CALLOUT_ARROW_COLLAPSED
                            } else {
                                CALLOUT_ARROW_EXPANDED
                            };
                            ui.label(
                                RichText::new(arrow)
                                    .color(title_color)
                                    .font(FontId::proportional(font_size * 0.7)),
                            );

                            ui.label(
                                RichText::new(title_text)
                                    .color(title_color)
                                    .font(FontId::proportional(font_size))
                                    .strong(),
                            );
                        });

                        // Place a clickable rect over the title row for collapse toggle
                        let title_rect = title_row.response.rect;
                        let click_response = ui.allocate_rect(title_rect, egui::Sense::click());
                        if click_response.clicked() {
                            ui.data_mut(|d| {
                                let val = d.get_persisted_mut_or(callout_id, default_collapsed);
                                *val = !*val;
                            });
                        }
                        // Show pointer cursor on hover
                        if click_response.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }

                        if !is_collapsed {
                            ui.add_space(2.0);
                            for child in &node.children {
                                render_node_with_structural_keys(
                                    ui,
                                    child,
                                    source,
                                    edit_state,
                                    session,
                                    structural_state,
                                    colors,
                                    font_size,
                                    editor_font,
                                    indent_level + 1,
                                    None,
                                    None,
                                    paragraph_indent,
                                    header_spacing,
                                );
                            }
                        }
                    });
                    ui.min_rect()
                });
            content_paint_rect = scroll_out.inner;
        });
        inner.response
    });

    paint_callout_chrome(
        group_response.response.rect,
        content_paint_rect,
        BASE_INDENT,
        BORDER_WIDTH,
        border_color,
        bg_color,
        ui.painter(),
    );
}

/// Render a list with structural key support for items.
fn render_list_with_structural_keys(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    structural_state: &mut StructuralEditState,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
    list_type: &ListType,
) {
    // Add small top margin for top-level lists
    if indent_level == 0 {
        ui.add_space(4.0);
    }

    let mut item_number = match list_type {
        ListType::Ordered { start, .. } => *start,
        ListType::Bullet => 0,
    };

    for (idx, child) in node.children.iter().enumerate() {
        // Handle both regular list items (Item) and task list items (TaskItem)
        // Note: In some markdown AST structures, task lists have TaskItem as direct
        // children of List, not wrapped in an Item node
        let should_render = matches!(
            &child.node_type,
            MarkdownNodeType::Item | MarkdownNodeType::TaskItem { .. }
        );

        if should_render {
            render_list_item_with_structural_keys(
                ui,
                child,
                source,
                edit_state,
                session,
                structural_state,
                colors,
                font_size,
                editor_font,
                indent_level,
                list_type,
                item_number,
                idx,
            );
            item_number += 1;
        }
    }

    if indent_level == 0 {
        ui.add_space(4.0);
    }
}

/// Render a single list item with structural key support.
fn render_list_item_with_structural_keys(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    structural_state: &mut StructuralEditState,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
    list_type: &ListType,
    item_number: u32,
    item_index: usize,
) {
    // Check if this node IS a TaskItem (direct child of List) or CONTAINS a TaskItem child
    let (is_task, task_checked) = if let MarkdownNodeType::TaskItem { checked } = &node.node_type {
        // The node itself is a TaskItem (task list structure)
        (true, *checked)
    } else {
        // Regular Item - check if it has a TaskItem child
        let task_child = node.children.iter().find_map(|c| {
            if let MarkdownNodeType::TaskItem { checked } = &c.node_type {
                Some(*checked)
            } else {
                None
            }
        });
        (task_child.is_some(), task_child.unwrap_or(false))
    };

    let para_node = node
        .children
        .iter()
        .find(|c| matches!(c.node_type, MarkdownNodeType::Paragraph));

    let child_blocks = list_item_child_blocks(node, para_node);

    // Check if paragraph has inline formatting (bold, italic, images, line breaks, etc.)
    // LineBreak must be included here because single-line TextEdit cannot render newlines,
    // and would display them as replacement characters (â–¡). See GitHub issue #41.
    // Also check for task items which need checkbox rendering
    let has_inline_formatting = para_node
        .map(|p| {
            let has_marks = p.children.iter().any(|c| {
                matches!(
                    c.node_type,
                    MarkdownNodeType::Strong
                        | MarkdownNodeType::Emphasis
                        | MarkdownNodeType::Strikethrough
                        | MarkdownNodeType::Link { .. }
                        | MarkdownNodeType::Wikilink { .. }
                        | MarkdownNodeType::Code(_)
                        | MarkdownNodeType::Image { .. }
                        | MarkdownNodeType::LineBreak
                        | MarkdownNodeType::Math { .. }
                        | MarkdownNodeType::TaskItem { .. }
                )
            });
            let has_entities = {
                let content = extract_list_item_content(source, p.start_line, p.end_line);
                crate::markdown::html_entities::contains_html_entities(&content)
            };
            has_marks || has_entities
        })
        .unwrap_or(false);

    // For simple text (no inline formatting), register editable node BEFORE the layout
    let simple_text_node_id = if !has_inline_formatting {
        if let Some(para) = para_node {
            let text = para.text_content();
            if !text.is_empty() {
                Some((
                    edit_state.add_node(text.clone(), para.start_line, para.end_line),
                    para.start_line,
                    para.end_line,
                ))
            } else {
                None
            }
        } else {
            let text: String = node
                .children
                .iter()
                .filter(|c| {
                    !matches!(
                        c.node_type,
                        MarkdownNodeType::List { .. } | MarkdownNodeType::TaskItem { .. }
                    )
                })
                .map(|c| c.text_content())
                .collect::<Vec<_>>()
                .join("");
            // Blank items (`- `) still get an empty editable block, matching
            // `collect_navigable_blocks`, so they can be clicked and arrowed into.
            if !text.is_empty() || crate::markdown::rendered_arrow_nav::list_item_is_blank(node) {
                // Without a paragraph only the marker line is item text; `node.end_line`
                // spans nested lists too, and a commit replaces the registered span.
                Some((
                    edit_state.add_node(text.clone(), node.start_line, node.start_line),
                    node.start_line,
                    node.start_line,
                ))
            } else {
                None
            }
        }
    } else {
        None
    };

    // Base indentation to align with content area + nested indent
    // Use 4.0 to match BASE_INDENT used by headings, paragraphs, code blocks, etc.
    let base_indent = 4.0;
    let nested_indent = indent_level as f32 * 20.0;
    let font_family = fonts::get_styled_font_family(false, false, editor_font);

    let available_width = ui.available_width();
    ui.horizontal(|ui| {
        ui.set_max_width(available_width);

        // Total indentation: base + nested
        ui.add_space(base_indent + nested_indent);

        // Render list marker (bullet, number, or checkbox for tasks)
        if is_task {
            let mut checked = task_checked;
            if crate::markdown::preview_locked_from_ui(ui) {
                ui.add_enabled(false, egui::Checkbox::new(&mut checked, ""));
            } else {
                let checkbox_response = ui.checkbox(&mut checked, "");

                if checkbox_response.changed() {
                    if let Some(source_line) = source.lines().nth(node.start_line.saturating_sub(1))
                    {
                        let new_line = if task_checked {
                            source_line.replace("[x]", "[ ]").replace("[X]", "[ ]")
                        } else {
                            source_line.replace("[ ]", "[x]")
                        };
                        update_source_line(source, node.start_line, &new_line);

                        let node_id = edit_state.add_node(
                            para_node.map(|p| p.text_content()).unwrap_or_default(),
                            node.start_line,
                            node.end_line,
                        );
                        if let Some(editable) = edit_state.get_node_mut(node_id) {
                            editable.modified = true;
                        }
                    }
                }
            }
            ui.add_space(2.0);
        } else {
            let marker = match list_type {
                ListType::Bullet => {
                    if indent_level == 0 {
                        "\u{2022}" // bullet â€¢
                    } else {
                        "\u{25E6}" // white bullet â—¦
                    }
                }
                .to_string(),
                ListType::Ordered { delimiter, .. } => format!("{}{}", item_number, delimiter),
            };

            ui.label(
                RichText::new(&marker)
                    .color(colors.list_marker)
                    .font(FontId::new(font_size, font_family.clone())),
            );
            ui.add_space(4.0);
        }

        // Render item content
        if has_inline_formatting {
            if let Some(para) = para_node {
                // Images (and other AST widgets) cannot be painted by LayoutJob.
                if node_contains_math(para) {
                    let cold_text =
                        extract_list_item_content(source, para.start_line, para.end_line);
                    render_math_formatted_session(
                        ui,
                        BlockRef::FormattedListItem {
                            line: para.start_line,
                            item: item_index as u32,
                            structural: true,
                        },
                        cold_text,
                        para,
                        source,
                        edit_state,
                        session,
                        colors,
                        font_size,
                        editor_font,
                        0.0,
                        0,
                        0.0,
                        true,
                    );
                } else if paragraph_needs_ast_inline_widgets(para) {
                    render_inline_content(
                        ui,
                        para,
                        source,
                        edit_state,
                        colors,
                        font_size,
                        editor_font,
                        0,
                    );
                } else {
                    // Formatted list items (structural): session-backed click-to-edit.
                    // Structural Enter handling stays disabled (mirrors prior code).
                    let _ = structural_state;
                    let block_ref = BlockRef::FormattedListItem {
                        line: para.start_line,
                        item: item_index as u32,
                        structural: true,
                    };
                    let cold_text =
                        extract_list_item_content(source, para.start_line, para.end_line);
                    let node_id =
                        edit_state.add_node(cold_text.clone(), para.start_line, para.end_line);
                    ensure_formatted_block_initialized(session, block_ref, cold_text);

                    let editing = session
                        .blocks
                        .get(&block_ref)
                        .map(|s| s.formatted_editing)
                        .unwrap_or(false);

                    if editing {
                        let (has_focus, selection) = render_session_formatted_edit_text(
                            ui,
                            block_ref,
                            session,
                            source,
                            edit_state,
                            font_size,
                            font_family.clone(),
                            colors.text,
                            0.0,
                            editor_font,
                            true,
                        );
                        if has_focus {
                            edit_state.set_focus(node_id, selection);
                        }
                    } else {
                        let raw_display = session
                            .blocks
                            .get(&block_ref)
                            .map(|s| s.text.clone())
                            .unwrap_or_default();
                        let wrap_w = ui.available_width();
                        let display_response = with_block_align_widget(ui, |ui| {
                            rendered_session::paint_formatted_block_display(
                                ui,
                                session,
                                block_ref,
                                &raw_display,
                                font_size,
                                editor_font,
                                colors.text,
                                colors.link,
                                colors.code_bg,
                                wrap_w,
                            )
                        });

                        let sense_id = block_ref.widget_id(ui).with("display_sense");
                        let sense_response =
                            ui.interact(display_response.rect, sense_id, egui::Sense::click());

                        let link_pointer = formatted_link_pointer(
                            ui,
                            session,
                            block_ref,
                            display_response.rect,
                            &raw_display,
                            font_size,
                            editor_font,
                            colors.text,
                            colors.link,
                            colors.code_bg,
                        );
                        if sense_response.clicked() && !link_pointer.opened {
                            enter_formatted_edit_on_display_click(
                                ui,
                                block_ref,
                                session,
                                source,
                                edit_state,
                                display_response.rect,
                                0.0,
                                &raw_display,
                                font_size,
                                editor_font,
                                colors.text,
                                colors.link,
                                colors.code_bg,
                            );
                        }
                        if sense_response.hovered() && !link_pointer.hovering_link {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
                        }
                    }
                }
            }
        } else if let Some((node_id, start_line, end_line)) = simple_text_node_id {
            // Simple text — session-backed buffer
            let block_ref = BlockRef::ListItem {
                line: start_line,
                item: item_index as u32,
            };
            // Only the paragraph's own lines are item text: without a paragraph node
            // `end_line` is the whole item, nested lists included.
            let text_end_line = para_node.map_or(start_line, |p| p.end_line);
            let cold_text = extract_list_item_content(source, start_line, text_end_line);
            let (has_focus, selection) = render_session_plain_text_block(
                ui,
                block_ref,
                session,
                source,
                edit_state,
                end_line,
                cold_text,
                font_size,
                font_family.clone(),
                colors.text,
                0.0,
                editor_font,
                true,
            );
            let _ = structural_state;
            if has_focus {
                edit_state.set_focus(node_id, selection);
            }
        }
    });

    // Everything else the item holds, in source order.
    for child in child_blocks {
        if let MarkdownNodeType::List {
            list_type: nested_type,
            ..
        } = &child.node_type
        {
            render_list_with_structural_keys(
                ui,
                child,
                source,
                edit_state,
                session,
                structural_state,
                colors,
                font_size,
                editor_font,
                indent_level + 1,
                nested_type,
            );
        } else {
            with_list_item_child_indent(ui, indent_level, |ui| {
                render_node_with_structural_keys(
                    ui,
                    child,
                    source,
                    edit_state,
                    session,
                    structural_state,
                    colors,
                    font_size,
                    editor_font,
                    0,
                    None,
                    None,
                    ParagraphIndent::Off,
                    HeaderSpacing::default(),
                );
            });
        }
    }
}

/// Render a paragraph as an editable widget.
fn render_paragraph(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
    paragraph_indent: ParagraphIndent,
) {
    if node_contains_math(node) {
        let cjk_indent = if indent_level == 0 {
            paragraph_indent.to_pixels(font_size).unwrap_or(0.0)
        } else {
            0.0
        };
        let cold_text = extract_paragraph_content(source, node.start_line, node.end_line);
        render_math_formatted_session(
            ui,
            BlockRef::FormattedParagraph {
                line: node.start_line,
                structural: false,
            },
            cold_text,
            node,
            source,
            edit_state,
            session,
            colors,
            font_size,
            editor_font,
            4.0 + indent_level as f32 * 20.0,
            indent_level,
            cjk_indent,
            false,
        );
        return;
    }
    if paragraph_needs_ast_inline_widgets(node) {
        let available_width = ui.available_width();
        ui.horizontal(|ui| {
            ui.set_max_width(available_width);
            render_inline_content(
                ui,
                node,
                source,
                edit_state,
                colors,
                font_size,
                editor_font,
                indent_level,
            );
        });
        return;
    }

    // Check if paragraph contains any special inline elements (links, formatting)
    let has_inline_elements = node.children.iter().any(|c| {
        matches!(
            c.node_type,
            MarkdownNodeType::Link { .. }
                | MarkdownNodeType::Wikilink { .. }
                | MarkdownNodeType::Strong
                | MarkdownNodeType::Emphasis
                | MarkdownNodeType::Strikethrough
                | MarkdownNodeType::Code(_)
        )
    });
    let has_html_entities = source_slice_has_html_entities(source, node.start_line, node.end_line);

    // Get font family for regular (non-styled) text
    let font_family = fonts::get_styled_font_family(false, false, editor_font);

    // Calculate CJK paragraph indentation (only for top-level paragraphs)
    let cjk_indent = if indent_level == 0 {
        paragraph_indent.to_pixels(font_size).unwrap_or(0.0)
    } else {
        0.0
    };

    if has_inline_elements || has_html_entities {
        // Formatted paragraphs (non-structural): session-backed click-to-edit.
        let block_ref = BlockRef::FormattedParagraph {
            line: node.start_line,
            structural: false,
        };
        let cold_text = extract_paragraph_content(source, node.start_line, node.end_line);
        let node_id = edit_state.add_node(cold_text.clone(), node.start_line, node.end_line);
        ensure_formatted_block_initialized(session, block_ref, cold_text);

        let editing = session
            .blocks
            .get(&block_ref)
            .map(|s| s.formatted_editing)
            .unwrap_or(false);
        let base_indent = 4.0 + indent_level as f32 * 20.0;
        let available_width = ui.available_width();

        if editing {
            let (has_focus, selection) = ui
                .horizontal(|ui| {
                    ui.set_max_width(available_width);
                    ui.add_space(base_indent);
                    render_session_formatted_edit_text(
                        ui,
                        block_ref,
                        session,
                        source,
                        edit_state,
                        font_size,
                        font_family.clone(),
                        colors.text,
                        cjk_indent,
                        editor_font,
                        false,
                    )
                })
                .inner;
            if has_focus {
                edit_state.set_focus(node_id, selection);
            }
        } else {
            let raw_display = session
                .blocks
                .get(&block_ref)
                .map(|s| s.text.clone())
                .unwrap_or_default();
            let display_response = ui
                .horizontal(|ui| {
                    ui.set_max_width(available_width);
                    ui.add_space(base_indent);

                    if cjk_indent > 0.0 {
                        ui.add_space(cjk_indent);
                    }
                    let wrap_w = ui.available_width();
                    with_block_align_widget(ui, |ui| {
                        rendered_session::paint_formatted_block_display(
                            ui,
                            session,
                            block_ref,
                            &raw_display,
                            font_size,
                            editor_font,
                            colors.text,
                            colors.link,
                            colors.code_bg,
                            wrap_w,
                        )
                    })
                })
                .inner;

            let sense_id = block_ref.widget_id(ui).with("display_sense");
            let sense_response = ui.interact(display_response.rect, sense_id, egui::Sense::click());

            let link_pointer = formatted_link_pointer(
                ui,
                session,
                block_ref,
                display_response.rect,
                &raw_display,
                font_size,
                editor_font,
                colors.text,
                colors.link,
                colors.code_bg,
            );
            if sense_response.clicked() && !link_pointer.opened {
                enter_formatted_edit_on_display_click(
                    ui,
                    block_ref,
                    session,
                    source,
                    edit_state,
                    display_response.rect,
                    0.0,
                    &raw_display,
                    font_size,
                    editor_font,
                    colors.text,
                    colors.link,
                    colors.code_bg,
                );
            }
            if sense_response.hovered() && !link_pointer.hovering_link {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
            }
        }
    } else {
        // Simple text-only paragraph — session-backed buffer.
        let text = node.text_content();
        let node_id = edit_state.add_node(text.clone(), node.start_line, node.end_line);
        let block_ref = BlockRef::Paragraph {
            line: node.start_line,
        };
        let source_text = extract_paragraph_content(source, node.start_line, node.end_line);

        let available_width = ui.available_width();
        let (has_focus, selection) = ui
            .horizontal(|ui| {
                ui.set_max_width(available_width);
                ui.add_space(4.0 + indent_level as f32 * 20.0);

                render_session_plain_text_block(
                    ui,
                    block_ref,
                    session,
                    source,
                    edit_state,
                    node.end_line,
                    source_text,
                    font_size,
                    font_family.clone(),
                    colors.text,
                    cjk_indent,
                    editor_font,
                    false,
                )
            })
            .inner;

        if has_focus {
            edit_state.set_focus(node_id, selection);
        }
    }
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
// Text Style Accumulator
// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

/// Accumulated text styles for nested formatting.
/// Tracks bold, italic, and strikethrough states that can be combined.
#[derive(Debug, Clone, Copy, Default)]
struct TextStyle {
    /// Whether text should be bold
    bold: bool,
    /// Whether text should be italic
    italic: bool,
    /// Whether text should be strikethrough
    strikethrough: bool,
}

impl TextStyle {
    /// Create a new default (unstyled) text style.
    fn new() -> Self {
        Self::default()
    }

    /// Create a new style with bold enabled.
    fn with_bold(mut self) -> Self {
        self.bold = true;
        self
    }

    /// Create a new style with italic enabled.
    fn with_italic(mut self) -> Self {
        self.italic = true;
        self
    }

    /// Create a new style with strikethrough enabled.
    fn with_strikethrough(mut self) -> Self {
        self.strikethrough = true;
        self
    }

    /// Apply this style to a RichText with proper font family.
    ///
    /// This uses explicit font families for bold/italic instead of relying
    /// on egui's `.strong()` method which may not work with all fonts.
    fn apply(&self, text: RichText, font_size: f32, editor_font: &EditorFont) -> RichText {
        // Get the appropriate font family for the style combination
        let family = fonts::get_styled_font_family(self.bold, self.italic, editor_font);
        let mut styled = text.font(FontId::new(font_size, family));

        // Strikethrough is a separate decoration, not a font variant
        if self.strikethrough {
            styled = styled.strikethrough();
        }
        styled
    }
}

/// Compute the character index in plain displayed text from a click using egui's Galley.
///
/// Used for headings and other single-font blocks. Formatted inline blocks use
/// [`FormattedBlockLayout`](crate::markdown::rendered_session::FormattedBlockLayout) instead.
fn compute_displayed_cursor_index(
    ui: &Ui,
    displayed_text: &str,
    click_pos: egui::Pos2,
    text_rect: egui::Rect,
    font_size: f32,
    editor_font: &EditorFont,
    leading_indent: f32,
) -> usize {
    if displayed_text.is_empty() {
        return 0;
    }

    let wrap_width = text_rect.width().max(1.0);
    let local_pos = egui::Vec2::new(
        (click_pos.x - text_rect.min.x - leading_indent).max(0.0),
        click_pos.y - text_rect.min.y,
    );

    let starts_with_bold = displayed_text.starts_with("**") || displayed_text.starts_with("__");
    let font_family = fonts::get_styled_font_family(starts_with_bold, false, editor_font);
    let font_id = FontId::new(font_size, font_family);
    let galley = ui.fonts_mut(|f| {
        f.layout(
            displayed_text.to_owned(),
            font_id,
            Color32::PLACEHOLDER,
            wrap_width,
        )
    });

    galley
        .cursor_from_pos(local_pos)
        .index
        .min(displayed_text.chars().count())
}

/// Render inline content (text, links, bold, italic, etc.) with proper formatting.
fn render_inline_content(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
) {
    with_block_align_widget(ui, |ui| {
        let has_inline_math = node_has_inline_math(node);
        if has_inline_math {
            let text_ascent = preview_text_ascent(ui, font_size, editor_font);
            let mut row_ascent = text_ascent;
            accumulate_inline_math_ascent(ui, node, font_size, colors.text, &mut row_ascent);
            ui.ctx().data_mut(|data| {
                data.insert_temp(crate::markdown::math::math_row_ascent_id(), row_ascent);
            });
        }
        let paint = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(4.0 + indent_level as f32 * 20.0);

            let style = TextStyle::new();
            for child in &node.children {
                render_inline_node(
                    ui,
                    child,
                    source,
                    edit_state,
                    colors,
                    font_size,
                    editor_font,
                    style,
                );
            }
        };
        if has_inline_math {
            ui.with_layout(
                egui::Layout::left_to_right(egui::Align::TOP).with_main_wrap(true),
                paint,
            );
            ui.ctx()
                .data_mut(|data| data.remove::<f32>(crate::markdown::math::math_row_ascent_id()));
        } else {
            ui.horizontal_wrapped(paint);
        }
    });
}

fn paint_math_formula(
    ui: &mut Ui,
    literal: &str,
    display: bool,
    font_size: f32,
    colors: &EditorColors,
) {
    let source = crate::markdown::math::delimited_source(literal, display);
    if !render_math_enabled(ui) {
        ui.label(RichText::new(source).color(colors.quote_text));
        return;
    }
    match crate::markdown::math::render_math_image(
        ui.ctx(),
        literal,
        display,
        font_size,
        colors.text,
    ) {
        Ok(image) => {
            if display {
                place_display_formula(ui, &image);
            } else {
                place_inline_formula(ui, &image);
            }
        }
        Err(err) => {
            let tip = rust_i18n::t!("markdown.math.render_failed", error = err.to_string());
            ui.label(RichText::new(source).color(colors.quote_text))
                .on_hover_text(tip);
        }
    }
}

fn place_inline_formula(ui: &mut Ui, image: &crate::markdown::math::MathImage) {
    let row_ascent = ui.ctx().data(|data| {
        data.get_temp::<f32>(crate::markdown::math::math_row_ascent_id())
            .unwrap_or(image.baseline_from_top)
    });
    let pad = (row_ascent - image.baseline_from_top).max(0.0);
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(
            image.logical_width.max(1.0),
            pad + image.logical_height.max(1.0),
        ),
        egui::Sense::hover(),
    );
    let image_rect = egui::Rect::from_min_size(
        rect.min + egui::vec2(0.0, pad),
        egui::vec2(image.logical_width.max(1.0), image.logical_height.max(1.0)),
    );
    ui.painter().image(
        image.texture.id(),
        image_rect,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}

fn place_display_formula(ui: &mut Ui, image: &crate::markdown::math::MathImage) {
    ui.end_row();
    let avail = ui.available_width().max(1.0);
    let mut width = image.logical_width.max(1.0);
    let mut height = image.logical_height.max(1.0);
    if width > avail {
        let scale = avail / width;
        width = avail;
        height *= scale;
    }
    let left = ((avail - width) * 0.5).max(0.0);
    if left > 0.0 {
        ui.add_space(left);
    }
    let sized = egui::load::SizedTexture::new(image.texture.id(), egui::vec2(width, height));
    ui.add(egui::Image::from_texture(sized));
    ui.end_row();
}

fn preview_text_ascent(ui: &Ui, font_size: f32, editor_font: &EditorFont) -> f32 {
    let family = fonts::get_styled_font_family(false, false, editor_font);
    let galley = ui.fonts_mut(|fonts| {
        fonts.layout_no_wrap(
            "Mg".to_owned(),
            FontId::new(font_size, family),
            Color32::PLACEHOLDER,
        )
    });
    galley
        .rows
        .first()
        .and_then(|row| row.glyphs.first().map(|glyph| glyph.pos.y))
        .filter(|ascent| ascent.is_finite() && *ascent > 0.0)
        .unwrap_or(font_size * 0.8)
}

fn accumulate_inline_math_ascent(
    ui: &Ui,
    node: &MarkdownNode,
    font_size: f32,
    color: Color32,
    row_ascent: &mut f32,
) {
    match &node.node_type {
        MarkdownNodeType::Math {
            literal,
            display: false,
        } => {
            if render_math_enabled(ui) {
                let rgba = [color.r(), color.g(), color.b(), color.a()];
                if let Ok(raster) = crate::markdown::math::render_math(
                    literal,
                    false,
                    font_size,
                    rgba,
                    ui.ctx().pixels_per_point(),
                ) {
                    let baseline = raster.baseline_from_top / raster.pixels_per_point.max(0.25);
                    *row_ascent = row_ascent.max(baseline);
                }
            }
        }
        MarkdownNodeType::Math { display: true, .. } => {}
        _ => {
            for child in &node.children {
                accumulate_inline_math_ascent(ui, child, font_size, color, row_ascent);
            }
        }
    }
}

fn paint_text_on_math_baseline(
    ui: &mut Ui,
    text: &str,
    color: Color32,
    font_size: f32,
    editor_font: &EditorFont,
    style: TextStyle,
    styled: RichText,
) {
    let row_ascent = ui.ctx().data(|data| {
        data.get_temp::<f32>(crate::markdown::math::math_row_ascent_id())
            .unwrap_or(0.0)
    });
    if row_ascent <= 0.0 {
        ui.label(styled);
        return;
    }
    let family = fonts::get_styled_font_family(style.bold, style.italic, editor_font);
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    job.append(
        text,
        0.0,
        egui::text::TextFormat {
            font_id: FontId::new(font_size, family),
            color,
            strikethrough: if style.strikethrough {
                egui::Stroke::new(1.0, color)
            } else {
                egui::Stroke::NONE
            },
            ..Default::default()
        },
    );
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let text_ascent = galley
        .rows
        .first()
        .and_then(|row| row.glyphs.first().map(|glyph| glyph.pos.y))
        .unwrap_or(0.0);
    let pad = (row_ascent - text_ascent).max(0.0);
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(galley.size().x, pad + galley.size().y),
        egui::Sense::hover(),
    );
    ui.painter()
        .galley(rect.min + egui::vec2(0.0, pad), galley, color);
}

/// Render a single inline node (text, link, bold, italic, etc.).
/// The `style` parameter accumulates formatting from parent nodes to handle nested emphasis.
fn render_inline_node(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    style: TextStyle,
) {
    match &node.node_type {
        MarkdownNodeType::Text(text) => {
            let rich_text = RichText::new(text).color(colors.text);
            let styled = style.apply(rich_text, font_size, editor_font);
            paint_text_on_math_baseline(
                ui,
                text,
                colors.text,
                font_size,
                editor_font,
                style,
                styled,
            );
        }

        MarkdownNodeType::Math { literal, display } => {
            paint_math_formula(ui, literal, *display, font_size, colors);
        }

        MarkdownNodeType::Link {
            url,
            title,
            link_kind,
        } => {
            // Render link as editable text with link styling
            // Note: links don't inherit text styles to maintain their distinct appearance
            render_link(
                ui, node, source, edit_state, colors, font_size, url, title, *link_kind,
            );
        }

        MarkdownNodeType::Wikilink { target, display } => {
            render_wikilink(ui, colors, font_size, target, display.as_deref());
        }

        MarkdownNodeType::Strong => {
            // Add bold to the style and render children with accumulated styles
            let new_style = style.with_bold();
            for child in &node.children {
                render_inline_node(
                    ui,
                    child,
                    source,
                    edit_state,
                    colors,
                    font_size,
                    editor_font,
                    new_style,
                );
            }
        }

        MarkdownNodeType::Emphasis => {
            // Add italic to the style and render children with accumulated styles
            let new_style = style.with_italic();
            for child in &node.children {
                render_inline_node(
                    ui,
                    child,
                    source,
                    edit_state,
                    colors,
                    font_size,
                    editor_font,
                    new_style,
                );
            }
        }

        MarkdownNodeType::Strikethrough => {
            // Add strikethrough to the style and render children with accumulated styles
            let new_style = style.with_strikethrough();
            for child in &node.children {
                render_inline_node(
                    ui,
                    child,
                    source,
                    edit_state,
                    colors,
                    font_size,
                    editor_font,
                    new_style,
                );
            }
        }

        MarkdownNodeType::Code(code) => {
            // Inline code has its own styling - doesn't inherit text styles
            ui.label(
                RichText::new(code)
                    .color(colors.code_text)
                    .font(FontId::monospace(font_size * 0.9))
                    .background_color(colors.code_bg),
            );
        }

        MarkdownNodeType::Kbd => {
            render_kbd_span(
                ui,
                node,
                source,
                edit_state,
                colors,
                font_size,
                editor_font,
                style,
            );
        }

        MarkdownNodeType::Superscript => {
            render_script_span(
                ui,
                node,
                source,
                edit_state,
                colors,
                font_size,
                editor_font,
                style,
                true,
            );
        }

        MarkdownNodeType::Subscript => {
            render_script_span(
                ui,
                node,
                source,
                edit_state,
                colors,
                font_size,
                editor_font,
                style,
                false,
            );
        }

        MarkdownNodeType::Image {
            url,
            title,
            width,
            height,
        } => {
            // Images break out of the inline flow - end the current row and render as block
            ui.end_row();
            render_image(ui, node, colors, font_size, url, title, *width, *height);
        }

        MarkdownNodeType::SoftBreak => {
            let hardbreaks = ui.memory(|mem| {
                mem.data
                    .get_temp::<bool>(egui::Id::new("strict_line_breaks"))
                    .unwrap_or(false)
            });
            if hardbreaks {
                ui.end_row();
            } else {
                ui.label(" ");
            }
        }

        MarkdownNodeType::LineBreak => {
            ui.end_row();
        }

        MarkdownNodeType::HtmlInline(html) => {
            if crate::markdown::html_entities::is_entity_or_plain_text(html) {
                let decoded = crate::markdown::html_entities::decode_html_entities(html);
                let rich_text = RichText::new(&decoded).color(colors.text);
                let styled = style.apply(rich_text, font_size, editor_font);
                ui.label(styled);
            } else {
                ui.label(
                    RichText::new("«HTML»")
                        .color(colors.quote_text)
                        .small()
                        .italics(),
                );
            }
        }

        _ => {
            // For other nodes with children, render them with current style
            if !node.children.is_empty() {
                for child in &node.children {
                    render_inline_node(
                        ui,
                        child,
                        source,
                        edit_state,
                        colors,
                        font_size,
                        editor_font,
                        style,
                    );
                }
            } else {
                // For leaf nodes, just render text content with current style
                let text = node.text_content();
                if !text.is_empty() {
                    let rich_text = RichText::new(&text).color(colors.text);
                    let styled = style.apply(rich_text, font_size, editor_font);
                    ui.label(styled);
                }
            }
        }
    }
}

/// Refresh cached [`CodeBlockData`] from parsed fence content without discarding an
/// in-progress TextEdit draft (keystrokes must not match `literal` until commit).
fn sync_codeblock_data_from_parsed(
    code_data: &mut CodeBlockData,
    literal: &str,
    language: &str,
    text_edit_id: egui::Id,
    ctx: &egui::Context,
    preview_locked: bool,
    start_line: usize,
) {
    let editor_focused = ctx.memory(|m| m.has_focus(text_edit_id));
    if editor_focused {
        code_data.is_editing = true;
    }

    if preview_locked {
        if code_data.is_editing {
            log::debug!(
                "Code block edit session ended: preview_lock (line {})",
                start_line
            );
        }
        *code_data = CodeBlockData::new(literal, language);
        return;
    }

    if code_data.is_editing || editor_focused {
        if !code_data.is_modified() && code_data.language != language {
            code_data.language = language.to_string();
        }
        return;
    }

    if code_data.code != literal || code_data.language != language {
        if code_data.is_editing {
            log::debug!(
                "Code block edit session ended: reparse (line {})",
                start_line
            );
        }
        *code_data = CodeBlockData::new(literal, language);
    }
}

/// Render a code block as an editable widget with syntax highlighting and language selection.
///
/// This function detects mermaid code blocks and routes them to the specialized
/// mermaid rendering widget for diagram visualization.
fn render_code_block(
    ui: &mut Ui,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    colors: &EditorColors,
    font_size: f32,
    language: &str,
    literal: &str,
    node: &MarkdownNode,
) {
    // Base left indent to align with paragraphs and headers
    const BASE_INDENT: f32 = 4.0;

    // Check if this is a mermaid diagram block
    // Mermaid blocks get special rendering with diagram type detection
    if language.eq_ignore_ascii_case("mermaid") {
        render_mermaid_block(ui, source, edit_state, colors, font_size, literal, node);
        ui.add_space(PARAGRAPH_TRAILING_SPACE_Y);
        return;
    }

    // Determine if we're in dark mode based on the background color
    let dark_mode = colors.background.r() < 128;

    let block_ref = BlockRef::CodeBlock {
        start_line: node.start_line,
        end_line: node.end_line,
    };
    let text_edit_id = block_ref.widget_id(ui);
    let code_block_id = ui.make_persistent_id(("codeblock_chrome", node.start_line, node.end_line));

    // Convert EditorColors to WidgetColors for the code block widget
    let widget_colors = WidgetColors {
        text: colors.text,
        heading: colors.heading,
        code_bg: colors.code_bg,
        list_marker: colors.list_marker,
        muted: colors.quote_text,
    };

    // Store the code block data in egui's memory so it persists across frames
    let mut code_data = ui.memory_mut(|mem| {
        mem.data
            .get_temp_mut_or_insert_with(code_block_id.with("state"), || {
                CodeBlockData::new(literal, language)
            })
            .clone()
    });

    let preview_locked = crate::markdown::preview_locked_from_ui(ui);
    sync_codeblock_data_from_parsed(
        &mut code_data,
        literal,
        language,
        text_edit_id,
        ui.ctx(),
        preview_locked,
        node.start_line,
    );

    let was_editing = code_data.is_editing;
    if code_data.is_editing && session.active != Some(block_ref) {
        let ctx = ui.ctx().clone();
        let mut commit = |block: BlockRef, state: &mut rendered_session::BlockEditState| {
            commit_session_block(&ctx, block, state, source, edit_state);
        };
        session.close_active_ui(ui, CommitPolicy::SaveIfDirty, &mut commit);
        session.active = Some(block_ref);
    }

    // Add left indent and show code block widget.
    // Note: The EditableCodeBlock widget has its own internal horizontal scroll area
    // for the code content, so we don't need an outer scroll wrapper here.
    // We use ui.indent() to add the base indent while preserving proper layout.
    let output = ui
        .indent(code_block_id.with("indent"), |ui| {
            // Override indent amount (default is 18.0 which is too much)
            let saved_indent = ui.spacing().indent;
            ui.spacing_mut().indent = BASE_INDENT;

            let result = EditableCodeBlock::new(&mut code_data)
                .font_size(font_size)
                .dark_mode(dark_mode)
                .colors(widget_colors)
                .id(code_block_id)
                .text_edit_id(text_edit_id)
                .show(ui);

            ui.spacing_mut().indent = saved_indent;
            result
        })
        .inner;

    ui.add_space(PARAGRAPH_TRAILING_SPACE_Y);

    if output.text_edit_has_focus {
        if session.active != Some(block_ref) {
            let ctx = ui.ctx().clone();
            let mut commit = |block: BlockRef, state: &mut rendered_session::BlockEditState| {
                commit_session_block(&ctx, block, state, source, edit_state);
            };
            session.close_active_ui(ui, CommitPolicy::SaveIfDirty, &mut commit);
            session.active = Some(block_ref);
        }
        mark_session_active_clicked_if_clicked(ui);
    } else if output.changed && session.active == Some(block_ref) {
        session.active = None;
    } else if !code_data.is_editing && was_editing && session.active == Some(block_ref) {
        session.active = None;
    }

    // Handle changes — one undo group per edit session (Done / focus-out), not per keystroke.
    if !preview_locked {
        if output.changed {
            rendered_commit_undo::record_source_commit(ui.ctx(), source, |source| {
                update_code_block(
                    source,
                    node.start_line,
                    node.end_line,
                    &output.language,
                    &output.code,
                );
            });
            rendered_commit_undo::mark_break_after_commit(ui.ctx());
            code_data.mark_saved();

            let node_id = edit_state.add_node(output.code.clone(), node.start_line, node.end_line);
            if let Some(editable) = edit_state.get_node_mut(node_id) {
                editable.modified = true;
            }

            debug!(
                "Code block at line {} modified (language: {})",
                node.start_line, output.language
            );
        }
    }

    if !preview_locked && code_data.is_editing {
        let editor_id = rendered_editor_id_from_ui(ui);
        let source_epoch = commit_source_epoch_from_ui(ui, editor_id);
        persist_rendered_codeblock_widget(
            ui.ctx(),
            editor_id,
            source_epoch,
            node.start_line,
            &code_data,
        );
    }

    ui.memory_mut(|mem| {
        mem.data.insert_temp(code_block_id.with("state"), code_data);
    });

    // Handle "Insert as block" requests from the run output panel — append a
    // fenced ```output block right after the current code block.
    if !preview_locked {
        if let Some(body) = output.insert_output_below {
            insert_output_block_after(source, node.end_line, &body);
            let node_id = edit_state.add_node(output.code.clone(), node.start_line, node.end_line);
            if let Some(editable) = edit_state.get_node_mut(node_id) {
                editable.modified = true;
            }
        }
    }
}

/// Append a fenced ```output block to `source` immediately after `end_line`
/// (1-indexed). Used by the inline run-output panel's "Insert as block" action.
fn insert_output_block_after(source: &mut String, end_line: usize, body: &str) {
    let ending = LineEnding::detect_from_content(source);
    let mut lines: Vec<String> = LineEnding::split_lines(source)
        .into_iter()
        .map(|s| s.to_string())
        .collect();
    let insert_idx = end_line.min(lines.len());
    let block_body = body.trim_end_matches('\n').to_string();
    let mut block: Vec<String> = vec![String::new(), "```output".to_string()];
    if block_body.is_empty() {
        block.push(String::new());
    } else {
        for line in block_body.lines() {
            block.push(line.to_string());
        }
    }
    block.push("```".to_string());
    let tail = lines.split_off(insert_idx);
    lines.extend(block);
    lines.extend(tail);
    *source = ending.join_lines(lines);
}

/// Render a mermaid diagram block with specialized visualization.
///
/// Mermaid blocks are detected by the `mermaid` language tag and rendered
/// with diagram type indicators and styled source view. This provides better
/// UX than treating them as regular code blocks.
///
/// # Features
/// - Automatic diagram type detection (flowchart, sequence, class, etc.)
/// - Visual indicator showing the diagram type
/// - Syntax-highlighted source code view
/// - Distinct styling to differentiate from regular code blocks
///
/// # Future Enhancements
/// - SVG rendering via kroki.io API integration
/// - Caching of rendered diagrams
/// - Real-time preview updates
fn render_mermaid_block(
    ui: &mut Ui,
    _source: &mut String,
    _edit_state: &mut EditState,
    colors: &EditorColors,
    font_size: f32,
    literal: &str,
    node: &MarkdownNode,
) {
    // Base left indent to align with paragraphs and headers
    const BASE_INDENT: f32 = 4.0;

    // Determine if we're in dark mode based on the background color
    let dark_mode = colors.background.r() < 128;

    // Mix tab-scoped editor id + source hash so two tabs / two diagrams
    // at the same line do not share widget or popup memory.
    let editor_id = ui
        .memory(|mem| {
            mem.data
                .get_temp::<egui::Id>(egui::Id::new("ferrite.rendered_editor_id"))
        })
        .unwrap_or_else(|| ui.id());
    let source_hash = blake3::hash(literal.as_bytes());
    let mermaid_block_id = egui::Id::new((
        "mermaid_block",
        editor_id,
        node.start_line,
        *source_hash.as_bytes(),
    ));
    let mermaid_state_id = egui::Id::new(("mermaid_block", editor_id, node.start_line));

    // Convert EditorColors to WidgetColors for the mermaid widget
    let widget_colors = WidgetColors {
        text: colors.text,
        heading: colors.heading,
        code_bg: colors.code_bg,
        list_marker: colors.list_marker,
        muted: colors.quote_text,
    };

    // Store the mermaid block data in egui's memory so it persists across frames
    let mut mermaid_data = ui.memory_mut(|mem| {
        mem.data
            .get_temp_mut_or_insert_with(mermaid_state_id.with("state"), || {
                MermaidBlockData::new(literal)
            })
            .clone()
    });

    // Check if the source content has changed (e.g., edited in raw mode)
    // If so, update the cached data to match the current parsed content while
    // preserving the last successfully rendered source (so a transient parse
    // failure during typing keeps the previous diagram visible).
    if mermaid_data.source != literal {
        let preserved_good = mermaid_data.last_good_source.clone();
        let preserved_err = mermaid_data.last_error.clone();
        mermaid_data = MermaidBlockData::new(literal);
        mermaid_data.last_good_source = preserved_good;
        mermaid_data.last_error = preserved_err;
    }

    // Add left indent and show mermaid block widget.
    // Note: The MermaidBlock widget has its own internal horizontal scroll area
    // for the diagram content, so we don't need an outer scroll wrapper here.
    let output = ui
        .indent(mermaid_block_id.with("indent"), |ui| {
            // Override indent amount (default is 18.0 which is too much)
            let saved_indent = ui.spacing().indent;
            ui.spacing_mut().indent = BASE_INDENT;

            let result = MermaidBlock::new(&mut mermaid_data)
                .font_size(font_size)
                .dark_mode(dark_mode)
                .colors(widget_colors)
                .id(mermaid_block_id)
                .show(ui);

            ui.spacing_mut().indent = saved_indent;
            result
        })
        .inner;

    // Update stored data
    ui.memory_mut(|mem| {
        mem.data
            .insert_temp(mermaid_state_id.with("state"), mermaid_data);
    });

    if let Some(anchor) = output.open_anchor {
        MermaidPopupState::request_open(
            ui.ctx(),
            output.source,
            anchor,
            dark_mode,
            font_size,
            mermaid_block_id.value(),
            Some(output.layout_width).filter(|w| *w > 0.0),
        );
    }

    // Log if changes were detected (for debugging)
    if output.changed {
        debug!(
            "Mermaid block at line {} detected change (type: {:?})",
            node.start_line, output.diagram_type
        );
    }
}

/// Map table/cell alignment to egui block layout alignment.
fn table_alignment_to_egui(alignment: TableAlignment) -> egui::Align {
    match alignment {
        TableAlignment::Center => egui::Align::Center,
        TableAlignment::Right => egui::Align::RIGHT,
        TableAlignment::Left | TableAlignment::None => egui::Align::LEFT,
    }
}

fn block_text_align_memory_id() -> egui::Id {
    egui::Id::new("markdown_block_text_align")
}

fn with_block_text_align<R>(
    ui: &mut Ui,
    alignment: TableAlignment,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let prev = ui.ctx().memory(|mem| {
        mem.data
            .get_temp::<TableAlignment>(block_text_align_memory_id())
    });
    ui.ctx().memory_mut(|mem| {
        mem.data
            .insert_temp(block_text_align_memory_id(), alignment);
    });
    let result = add_contents(ui);
    ui.ctx().memory_mut(|mem| {
        if let Some(prev) = prev {
            mem.data.insert_temp(block_text_align_memory_id(), prev);
        } else {
            mem.data
                .remove::<TableAlignment>(block_text_align_memory_id());
        }
    });
    result
}

fn block_text_align_from_ui(ui: &Ui) -> TableAlignment {
    ui.ctx().memory(|mem| {
        mem.data
            .get_temp::<TableAlignment>(block_text_align_memory_id())
            .unwrap_or(TableAlignment::None)
    })
}

/// Position a shrink-wrapped child (e.g. formatted galley) inside an aligned `<div>`.
fn with_block_align_widget<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    match block_text_align_from_ui(ui) {
        TableAlignment::Center => {
            ui.horizontal(|ui| {
                ui.set_width(ui.available_width().max(0.0));
                ui.with_layout(
                    egui::Layout::left_to_right(egui::Align::Center).with_main_justify(true),
                    add_contents,
                )
                .inner
            })
            .inner
        }
        TableAlignment::Right => {
            ui.horizontal(|ui| {
                ui.set_width(ui.available_width().max(0.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), add_contents)
                    .inner
            })
            .inner
        }
        TableAlignment::Left | TableAlignment::None => add_contents(ui),
    }
}

/// Render a `<summary>` string that may contain inline HTML or markdown.
fn render_details_summary(
    ui: &mut Ui,
    summary: &str,
    source: &mut String,
    edit_state: &mut EditState,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
) {
    let doc = match crate::markdown::parser::parse_summary_markup(summary) {
        Ok(doc) => doc,
        Err(_) => {
            ui.label(
                RichText::new(summary)
                    .color(colors.text)
                    .font(FontId::proportional(font_size)),
            );
            return;
        }
    };

    let para = doc
        .root
        .children
        .iter()
        .find(|child| matches!(child.node_type, MarkdownNodeType::Paragraph));

    if let Some(para) = para {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let style = TextStyle::new();
            for child in &para.children {
                render_inline_node(
                    ui,
                    child,
                    source,
                    edit_state,
                    colors,
                    font_size,
                    editor_font,
                    style,
                );
            }
        });
    } else {
        ui.label(
            RichText::new(summary)
                .color(colors.text)
                .font(FontId::proportional(font_size)),
        );
    }
}

/// Passthrough indicator for HTML blocks outside the safe GitHub subset.
fn render_unrecognized_html_block(ui: &mut Ui, colors: &EditorColors, html: &str) {
    let trimmed = html.trim();
    if trimmed.starts_with("<!--") && trimmed.ends_with("-->") {
        return;
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("«HTML»")
                .color(colors.quote_text)
                .small()
                .italics(),
        );
    });
}

/// Render a GitHub-style aligned `<div>` block.
fn render_aligned_div(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
    paragraph_indent: ParagraphIndent,
    header_spacing: HeaderSpacing,
    alignment: TableAlignment,
) {
    const BASE_INDENT: f32 = 4.0;
    // Center text alignment is applied per-widget; block layout stays left-to-right.
    let layout_align = match alignment {
        TableAlignment::Right => egui::Align::RIGHT,
        _ => egui::Align::LEFT,
    };
    let available_width = ui.available_width();

    with_block_text_align(ui, alignment, |ui| {
        ui.horizontal(|ui| {
            ui.set_max_width(available_width);
            ui.add_space(BASE_INDENT);
            ui.with_layout(egui::Layout::top_down(layout_align), |ui| {
                ui.set_width((available_width - BASE_INDENT).max(0.0));
                for child in &node.children {
                    render_node(
                        ui,
                        child,
                        source,
                        edit_state,
                        session,
                        colors,
                        font_size,
                        editor_font,
                        indent_level,
                        paragraph_indent,
                        header_spacing,
                    );
                }
            });
        });
    });
}

/// Render a GitHub-style `<details>/<summary>` collapsible block.
///
/// Default state is **closed** unless the source tag includes the `open` attribute.
fn render_details(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
    paragraph_indent: ParagraphIndent,
    header_spacing: HeaderSpacing,
    summary: &str,
    open: bool,
) {
    const BASE_INDENT: f32 = 4.0;
    let scope_id = ("details_render", node.start_line, node.end_line);
    let default_collapsed = !open;

    ui.push_id(scope_id, |ui| {
        let details_id = ui.make_persistent_id("collapsed");
        let is_collapsed = ui.data_mut(|d| *d.get_persisted_mut_or(details_id, default_collapsed));

        ui.horizontal(|ui| {
            ui.add_space(BASE_INDENT);
            ui.vertical(|ui| {
                let title_row = ui.horizontal(|ui| {
                    let arrow = if is_collapsed {
                        CALLOUT_ARROW_COLLAPSED
                    } else {
                        CALLOUT_ARROW_EXPANDED
                    };
                    ui.label(
                        RichText::new(arrow)
                            .color(colors.text)
                            .font(FontId::proportional(font_size * 0.7)),
                    );
                    if !summary.is_empty() {
                        render_details_summary(
                            ui,
                            summary,
                            source,
                            edit_state,
                            colors,
                            font_size,
                            editor_font,
                        );
                    }
                });

                let title_rect = title_row.response.rect;
                let click_response = ui.allocate_rect(title_rect, egui::Sense::click());
                if click_response.clicked() {
                    ui.data_mut(|d| {
                        let val = d.get_persisted_mut_or(details_id, default_collapsed);
                        *val = !*val;
                    });
                }
                if click_response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }

                if !is_collapsed {
                    ui.add_space(2.0);
                    for child in &node.children {
                        render_node(
                            ui,
                            child,
                            source,
                            edit_state,
                            session,
                            colors,
                            font_size,
                            editor_font,
                            indent_level + 1,
                            paragraph_indent,
                            header_spacing,
                        );
                    }
                }
            });
        });
    });
}

/// Render a block quote.
fn render_blockquote(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
    paragraph_indent: ParagraphIndent,
    header_spacing: HeaderSpacing,
) {
    // Base left indent to align with paragraphs and headers
    const BASE_INDENT: f32 = 4.0;
    const BORDER_WIDTH: f32 = 4.0;
    const BORDER_GAP: f32 = 8.0;

    // Create a stable ID for this blockquote's scroll area
    let blockquote_id = egui::Id::new(("blockquote", node.start_line));

    let available_width = ui.available_width();
    let group_response = ui.horizontal(|ui| {
        ui.set_max_width(available_width);
        ui.add_space(BASE_INDENT + BORDER_WIDTH + BORDER_GAP);

        // See issue #129: auto_shrink y must be true on horizontal-only scroll
        // areas so the perpendicular axis sizes to content height instead of
        // claiming all remaining viewport height (egui's `max(inner, content)`
        // rule for scroll_enabled=false / auto_shrink=false).
        egui::ScrollArea::horizontal()
            .id_salt(blockquote_id)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    for child in &node.children {
                        render_node(
                            ui,
                            child,
                            source,
                            edit_state,
                            session,
                            colors,
                            font_size,
                            editor_font,
                            indent_level + 1,
                            paragraph_indent,
                            header_spacing,
                        );
                    }
                });
            });
    });

    // Paint the quote border using the actual rendered content height
    let rect = group_response.response.rect;
    let border_rect = egui::Rect::from_min_size(
        egui::pos2(rect.min.x + BASE_INDENT, rect.min.y),
        Vec2::new(BORDER_WIDTH, rect.height()),
    );
    ui.painter()
        .rect_filled(border_rect, 0.0, colors.quote_border);
}

/// Render a callout (GitHub-style admonition) in non-structural mode.
fn render_callout(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
    paragraph_indent: ParagraphIndent,
    header_spacing: HeaderSpacing,
    callout_type: CalloutType,
    custom_title: Option<&str>,
    default_collapsed: bool,
) {
    const BASE_INDENT: f32 = 4.0;
    const BORDER_WIDTH: f32 = 4.0;
    const BORDER_GAP: f32 = 8.0;

    let is_dark = colors.background.r() < 128;
    let (border_color, bg_color, title_color) = callout_colors(callout_type, is_dark);

    // Scope all child widget IDs under a unique ID to prevent collisions
    let scope_id = ("callout_render", node.start_line, node.end_line);

    let mut content_paint_rect = egui::Rect::NOTHING;
    let group_response = ui.push_id(scope_id, |ui| {
        let callout_id = ui.make_persistent_id("collapsed");
        let is_collapsed = ui.data_mut(|d| *d.get_persisted_mut_or(callout_id, default_collapsed));

        let title_text = custom_title.unwrap_or(callout_type.display_name());
        let icon = callout_type.icon();

        let available_width = ui.available_width();
        let inner = ui.horizontal(|ui| {
            ui.set_max_width(available_width);
            ui.add_space(BASE_INDENT + BORDER_WIDTH + BORDER_GAP);

            // See issue #129: auto_shrink y must be true so this horizontal
            // scroll area shrinks to fit its content vertically and does not
            // monopolise the viewport height (which would push the next block
            // off-screen).
            let scroll_out = egui::ScrollArea::horizontal()
                .id_salt("scroll")
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        // Title row with icon and collapse toggle
                        let title_row = ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(icon)
                                    .color(title_color)
                                    .font(FontId::proportional(font_size)),
                            );

                            let arrow = if is_collapsed {
                                CALLOUT_ARROW_COLLAPSED
                            } else {
                                CALLOUT_ARROW_EXPANDED
                            };
                            ui.label(
                                RichText::new(arrow)
                                    .color(title_color)
                                    .font(FontId::proportional(font_size * 0.7)),
                            );

                            ui.label(
                                RichText::new(title_text)
                                    .color(title_color)
                                    .font(FontId::proportional(font_size))
                                    .strong(),
                            );
                        });

                        // Place a clickable rect over the title row for collapse toggle
                        let title_rect = title_row.response.rect;
                        let click_response = ui.allocate_rect(title_rect, egui::Sense::click());
                        if click_response.clicked() {
                            ui.data_mut(|d| {
                                let val = d.get_persisted_mut_or(callout_id, default_collapsed);
                                *val = !*val;
                            });
                        }
                        // Show pointer cursor on hover
                        if click_response.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }

                        if !is_collapsed {
                            ui.add_space(2.0);
                            for child in &node.children {
                                render_node(
                                    ui,
                                    child,
                                    source,
                                    edit_state,
                                    session,
                                    colors,
                                    font_size,
                                    editor_font,
                                    indent_level + 1,
                                    paragraph_indent,
                                    header_spacing,
                                );
                            }
                        }
                    });
                    ui.min_rect()
                });
            content_paint_rect = scroll_out.inner;
        });
        inner.response
    });

    paint_callout_chrome(
        group_response.response.rect,
        content_paint_rect,
        BASE_INDENT,
        BORDER_WIDTH,
        border_color,
        bg_color,
        ui.painter(),
    );
}

/// Render a list (ordered or unordered).
fn render_list(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
    list_type: &ListType,
) {
    // Add small top margin for top-level lists to separate from preceding content
    // This helps ensure clicks on the first list item don't accidentally hit the element above
    if indent_level == 0 {
        ui.add_space(4.0);
    }

    let mut item_number = match list_type {
        ListType::Ordered { start, .. } => *start,
        ListType::Bullet => 0,
    };

    for (child_idx, child) in node.children.iter().enumerate() {
        // Handle both regular list items (Item) and task list items (TaskItem)
        // Note: In some markdown AST structures, task lists have TaskItem as direct
        // children of List, not wrapped in an Item node
        let should_render = matches!(
            &child.node_type,
            MarkdownNodeType::Item | MarkdownNodeType::TaskItem { .. }
        );

        if should_render {
            render_list_item(
                ui,
                child,
                source,
                edit_state,
                session,
                colors,
                font_size,
                editor_font,
                indent_level,
                list_type,
                item_number,
                child_idx,
            );
            item_number += 1;
        }
    }

    // Add small spacing after top-level lists
    if indent_level == 0 {
        ui.add_space(4.0);
    }
}

/// Leading `>` markers and indentation of a paragraph continuation line.
fn continuation_indent(line: &str) -> &str {
    let rest = line[quote_and_indent_len(line)..].trim_start_matches([' ', '\t']);
    &line[..line.len() - rest.len()]
}

/// `line` of a block nested in a list item or quote, behind that container's
/// `prefix` (`continuation_indent` of the block's first source line). Code blocks and
/// tables are edited without it; written back bare they would leave the container.
fn with_container_prefix(prefix: &str, line: &str) -> String {
    if line.is_empty() {
        // No trailing whitespace on blank lines: `  ` becomes ``, `> ` becomes `>`.
        prefix.trim_end().to_string()
    } else {
        format!("{prefix}{line}")
    }
}

/// Raw editable text of a list item's paragraph (1-indexed inclusive source lines).
///
/// A list item may be hard-wrapped over several source lines; every one of them
/// belongs to the item. The first line loses its container prefix (indent, quote
/// markers, list marker); continuation lines lose only their indent and quote
/// markers, since such a line may begin with text that looks like a list marker.
/// `update_source_range` re-attaches both on commit.
fn extract_list_item_content(source: &str, start_line: usize, end_line: usize) -> String {
    extract_block_rows(source, start_line, end_line, split_list_item_prefix)
}

/// Source rows `start_line..=end_line` without their container prefixes: `split`
/// strips the first row's, continuation rows lose their indent and quote markers.
fn extract_block_rows(
    source: &str,
    start_line: usize,
    end_line: usize,
    split: fn(&str) -> (&str, &str),
) -> String {
    let lines = LineEnding::split_lines(source);
    if start_line == 0 || start_line > lines.len() {
        return String::new();
    }
    let end = end_line.clamp(start_line, lines.len());
    lines[(start_line - 1)..end]
        .iter()
        .enumerate()
        .map(|(row, line)| {
            if row == 0 {
                split(line).1
            } else {
                &line[continuation_indent(line).len()..]
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Inclusive end line of the paragraph a list-item block edits.
///
/// Falls back to `line` when no paragraph starts there, so a container span
/// (the whole item or list, nested lists included) is never taken for item text.
fn list_item_paragraph_end_line(source: &str, block: BlockRef, line: usize) -> usize {
    cache::get_or_parse(source)
        .ok()
        .and_then(|doc| {
            find_block_node_for_ref(&doc.root, block, line)
                .filter(|node| matches!(node.node_type, MarkdownNodeType::Paragraph))
                .map(|node| node.end_line)
        })
        .unwrap_or(line)
}

/// Drop newlines that an edit inserted into a list-item buffer.
///
/// The buffer mirrors the item's source lines, so the `\n` it was seeded with
/// stay. An item cannot gain lines in Rendered view though: Enter leaves the
/// edit and pasted line breaks are dropped, as before.
fn strip_inserted_newlines(before: &str, after: String) -> String {
    let mut prefix = before
        .bytes()
        .zip(after.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    while !after.is_char_boundary(prefix) {
        prefix -= 1;
    }
    let max_suffix = before.len().min(after.len()) - prefix;
    let mut suffix = before
        .bytes()
        .rev()
        .zip(after.bytes().rev())
        .take(max_suffix)
        .take_while(|(a, b)| a == b)
        .count();
    while !after.is_char_boundary(after.len() - suffix) {
        suffix -= 1;
    }

    let inserted_end = after.len() - suffix;
    let inserted = &after[prefix..inserted_end];
    if !inserted.contains('\n') {
        return after;
    }
    format!(
        "{}{}{}",
        &after[..prefix],
        inserted.replace('\n', ""),
        &after[inserted_end..]
    )
}

/// Text a list-item buffer commits: rows emptied by the edit are dropped, since a
/// blank source line would split the item into two paragraphs.
fn list_item_commit_text(text: &str) -> String {
    text.split('\n')
        .filter(|row| !row.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Extract raw paragraph content from source lines (1-indexed inclusive), with the
/// same row rules as `extract_list_item_content`.
fn extract_paragraph_content(source: &str, start_line: usize, end_line: usize) -> String {
    let raw = extract_block_rows(source, start_line, end_line, split_container_prefix);
    // Paragraphs inside a one-line aligned `<div>` share the wrapper's source
    // line; return inner markdown, not the HTML wrapper (ISS-33).
    if start_line == end_line {
        if let Some(inner) = crate::markdown::parser::inner_from_single_line_div_line(raw.trim()) {
            return inner;
        }
    }
    raw
}

/// Render a single list item.
fn render_list_item(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    indent_level: usize,
    list_type: &ListType,
    item_number: u32,
    item_index: usize,
) {
    // Check if this node IS a TaskItem (direct child of List) or CONTAINS a TaskItem child
    let (is_task, task_checked) = if let MarkdownNodeType::TaskItem { checked } = &node.node_type {
        // The node itself is a TaskItem (task list structure)
        (true, *checked)
    } else {
        // Regular Item - check if it has a TaskItem child
        let task_child = node.children.iter().find_map(|c| {
            if let MarkdownNodeType::TaskItem { checked } = &c.node_type {
                Some(*checked)
            } else {
                None
            }
        });
        (task_child.is_some(), task_child.unwrap_or(false))
    };

    // Find the paragraph node (contains the list item content)
    // For TaskItem nodes, the Paragraph is a direct child
    // For Item nodes, the Paragraph is also a direct child (sibling of TaskItem marker)
    let para_node = node
        .children
        .iter()
        .find(|c| matches!(c.node_type, MarkdownNodeType::Paragraph));

    // Note: Verbose per-frame debug logging removed to fix CPU usage issues on Intel Macs.
    // The original [LIST_ITEM_DEBUG] statements were causing ~50,000 log lines per 22 seconds.
    // See docs/technical/intel-mac-cpu-issue-analysis.md for details.

    let child_blocks = list_item_child_blocks(node, para_node);

    // Check if paragraph has inline formatting (bold, italic, images, line breaks, etc.)
    // LineBreak must be included here because single-line TextEdit cannot render newlines,
    // and would display them as replacement characters (â–¡). See GitHub issue #41.
    let has_inline_formatting = para_node
        .map(|p| {
            let has_marks = p.children.iter().any(|c| {
                matches!(
                    c.node_type,
                    MarkdownNodeType::Strong
                        | MarkdownNodeType::Emphasis
                        | MarkdownNodeType::Strikethrough
                        | MarkdownNodeType::Link { .. }
                        | MarkdownNodeType::Wikilink { .. }
                        | MarkdownNodeType::Code(_)
                        | MarkdownNodeType::Image { .. }
                        | MarkdownNodeType::LineBreak
                        | MarkdownNodeType::Math { .. }
                )
            });
            let has_entities = {
                let content = extract_list_item_content(source, p.start_line, p.end_line);
                crate::markdown::html_entities::contains_html_entities(&content)
            };
            has_marks || has_entities
        })
        .unwrap_or(false);

    // For simple text (no inline formatting), register editable node BEFORE the layout
    let simple_text_node_id = if !has_inline_formatting {
        if let Some(para) = para_node {
            let text = para.text_content();
            if !text.is_empty() {
                Some((
                    edit_state.add_node(text.clone(), para.start_line, para.end_line),
                    para.start_line,
                    para.end_line,
                ))
            } else {
                None
            }
        } else {
            let text: String = node
                .children
                .iter()
                .filter(|c| {
                    !matches!(
                        c.node_type,
                        MarkdownNodeType::List { .. } | MarkdownNodeType::TaskItem { .. }
                    )
                })
                .map(|c| c.text_content())
                .collect::<Vec<_>>()
                .join("");
            // Blank items (`- `) still get an empty editable block, matching
            // `collect_navigable_blocks`, so they can be clicked and arrowed into.
            if !text.is_empty() || crate::markdown::rendered_arrow_nav::list_item_is_blank(node) {
                // Without a paragraph only the marker line is item text; `node.end_line`
                // spans nested lists too, and a commit replaces the registered span.
                Some((
                    edit_state.add_node(text.clone(), node.start_line, node.start_line),
                    node.start_line,
                    node.start_line,
                ))
            } else {
                None
            }
        }
    } else {
        None
    };

    // Base indentation to align with content area + nested indent
    // Use 4.0 to match BASE_INDENT used by headings, paragraphs, code blocks, etc.
    let base_indent = 4.0;
    let nested_indent = indent_level as f32 * 20.0;
    let font_family = fonts::get_styled_font_family(false, false, editor_font);

    let available_width = ui.available_width();
    let focus_info: (bool, Option<(usize, usize)>, Option<usize>) =     ui.horizontal(|ui| {
        ui.set_max_width(available_width);

        // Total indentation: base + nested
        ui.add_space(base_indent + nested_indent);

        // Render list marker (bullet, number, or checkbox for tasks)
        if is_task {
            let mut checked = task_checked;
            if crate::markdown::preview_locked_from_ui(ui) {
                ui.add_enabled(false, egui::Checkbox::new(&mut checked, ""));
            } else {
                let checkbox_response = ui.checkbox(&mut checked, "");

                if checkbox_response.changed() {
                    if let Some(source_line) = source.lines().nth(node.start_line.saturating_sub(1)) {
                        let new_line = if task_checked {
                            source_line.replace("[x]", "[ ]").replace("[X]", "[ ]")
                        } else {
                            source_line.replace("[ ]", "[x]")
                        };
                        update_source_line(source, node.start_line, &new_line);

                        let node_id = edit_state.add_node(
                            para_node.map(|p| p.text_content()).unwrap_or_default(),
                            node.start_line,
                            node.end_line,
                        );
                        if let Some(editable) = edit_state.get_node_mut(node_id) {
                            editable.modified = true;
                        }
                    }
                }
            }
            ui.add_space(2.0);
        } else {
            let marker = match list_type {
                ListType::Bullet => {
                    if indent_level == 0 {
                        "\u{2022}" // bullet â€¢
                    } else {
                        "\u{25E6}" // white bullet â—¦
                    }
                }
                .to_string(),
                ListType::Ordered { delimiter, .. } => format!("{}{}", item_number, delimiter),
            };

            ui.label(
                RichText::new(&marker)
                    .color(colors.list_marker)
                    .font(FontId::new(font_size, font_family.clone())),
            );
            ui.add_space(4.0);
        }

        // Render item content
        if has_inline_formatting {
            if let Some(para) = para_node {
                // Images (and other AST widgets) cannot be painted by LayoutJob.
                if node_contains_math(para) {
                    let cold_text =
                        extract_list_item_content(source, para.start_line, para.end_line);
                    render_math_formatted_session(
                        ui,
                        BlockRef::FormattedListItem {
                            line: para.start_line,
                            item: item_index as u32,
                            structural: false,
                        },
                        cold_text,
                        para,
                        source,
                        edit_state,
                        session,
                        colors,
                        font_size,
                        editor_font,
                        0.0,
                        0,
                        0.0,
                        true,
                    );
                } else if paragraph_needs_ast_inline_widgets(para) {
                    render_inline_content(
                        ui,
                        para,
                        source,
                        edit_state,
                        colors,
                        font_size,
                        editor_font,
                        0,
                    );
                } else {
                // Formatted list items (non-structural): session-backed click-to-edit.
                // `item` must match `collect_navigable_blocks` / plain ListItem (child index),
                // not the display `item_number` (ordered lists often start at 1).
                let block_ref = BlockRef::FormattedListItem {
                    line: para.start_line,
                    item: item_index as u32,
                    structural: false,
                };
                let cold_text =
                    extract_list_item_content(source, para.start_line, para.end_line);
                let node_id = edit_state.add_node(cold_text.clone(), para.start_line, para.end_line);
                ensure_formatted_block_initialized(session, block_ref, cold_text);

                let editing = session
                    .blocks
                    .get(&block_ref)
                    .map(|s| s.formatted_editing)
                    .unwrap_or(false);

                if editing {
                    let (has_focus, selection) = render_session_formatted_edit_text(
                        ui,
                        block_ref,
                        session,
                        source,
                        edit_state,
                        font_size,
                        font_family.clone(),
                        colors.text,
                        0.0,
                        editor_font,
                        true,
                    );
                    if has_focus {
                        edit_state.set_focus(node_id, selection);
                    }
                } else {
                    let raw_display = session
                        .blocks
                        .get(&block_ref)
                        .map(|s| s.text.clone())
                        .unwrap_or_default();
                    let wrap_w = ui.available_width();
                    let display_response = with_block_align_widget(ui, |ui| {
                        rendered_session::paint_formatted_block_display(
                            ui,
                            session,
                            block_ref,
                            &raw_display,
                            font_size,
                            editor_font,
                            colors.text,
                            colors.link,
                            colors.code_bg,
                            wrap_w,
                        )
                    });

                    let sense_id = block_ref.widget_id(ui).with("display_sense");
                    let sense_response =
                        ui.interact(display_response.rect, sense_id, egui::Sense::click());

                    let link_pointer = formatted_link_pointer(
                        ui,
                        session,
                        block_ref,
                        display_response.rect,
                        &raw_display,
                        font_size,
                        editor_font,
                        colors.text,
                        colors.link,
                        colors.code_bg,
                    );
                    if sense_response.clicked() && !link_pointer.opened {
                        enter_formatted_edit_on_display_click(
                            ui,
                            block_ref,
                            session,
                            source,
                            edit_state,
                            display_response.rect,
                            0.0,
                            &raw_display,
                            font_size,
                            editor_font,
                            colors.text,
                            colors.link,
                            colors.code_bg,
                        );
                    }
                    if sense_response.hovered() && !link_pointer.hovering_link {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
                    }
                }
                }
            }
        } else if let Some((node_id, start_line, end_line)) = simple_text_node_id {
            // Simple text — session-backed buffer
            let block_ref = BlockRef::ListItem {
                line: start_line,
                item: item_index as u32,
            };
            // Only the paragraph's own lines are item text: without a paragraph node
            // `end_line` is the whole item, nested lists included.
            let text_end_line = para_node.map_or(start_line, |p| p.end_line);
            let cold_text = extract_list_item_content(source, start_line, text_end_line);
            let (has_focus, selection) = render_session_plain_text_block(
                ui,
                block_ref,
                session,
                source,
                edit_state,
                end_line,
                cold_text,
                font_size,
                font_family.clone(),
                colors.text,
                0.0,
                editor_font,
                true,
            );
            return (has_focus, selection, Some(node_id));
        } else {
            // Neither inline formatting path nor simple text path was taken.
            // This can happen with unusual list structures (e.g., list items containing
            // only nested lists, or empty list items). Use debug level since this fires
            // every frame and the fallback handles it gracefully.
            debug!(
                "List item at line {} has no paragraph: has_inline_formatting={}, simple_text_node_id={}, para_node={}, is_task={}",
                node.start_line,
                has_inline_formatting,
                simple_text_node_id.is_some(),
                para_node.is_some(),
                is_task
            );
            // Fallback: try to render any text content we can find
            let fallback_text = node.text_content();
            if !fallback_text.is_empty() {
                debug!(
                    "Fallback render for list item at line {} with text: '{}'",
                    node.start_line,
                    fallback_text.chars().take(50).collect::<String>()
                );
                ui.label(
                    RichText::new(&fallback_text)
                        .color(colors.text)
                        .font(FontId::new(font_size, font_family)),
                );
            }
        }
        (false, None, None)
    }).inner;

    // Track focus for list item
    if focus_info.0 {
        if let Some(node_id) = focus_info.2 {
            edit_state.set_focus(node_id, focus_info.1);
        }
    }

    // Everything else the item holds, in source order.
    for child in child_blocks {
        if let MarkdownNodeType::List {
            list_type: nested_type,
            ..
        } = &child.node_type
        {
            render_list(
                ui,
                child,
                source,
                edit_state,
                session,
                colors,
                font_size,
                editor_font,
                indent_level + 1,
                nested_type,
            );
        } else {
            with_list_item_child_indent(ui, indent_level, |ui| {
                render_node(
                    ui,
                    child,
                    source,
                    edit_state,
                    session,
                    colors,
                    font_size,
                    editor_font,
                    0,
                    ParagraphIndent::Off,
                    HeaderSpacing::default(),
                );
            });
        }
    }
}

/// Blocks of a list item that are drawn below its marker row, in source order.
///
/// The marker row shows the item's first paragraph (`para_node`). Whatever else the
/// item holds follows it: further paragraphs, code blocks, quotes, tables and nested
/// lists. Only the nested lists used to be drawn, so the rest of such an item was
/// missing from Rendered view. An item without a paragraph keeps the marker row's
/// joined-text fallback, which already shows its other children's text.
fn list_item_child_blocks<'a>(
    item: &'a MarkdownNode,
    para_node: Option<&MarkdownNode>,
) -> Vec<&'a MarkdownNode> {
    item.children
        .iter()
        .filter(|child| match (&child.node_type, para_node) {
            (MarkdownNodeType::List { .. }, _) => true,
            (MarkdownNodeType::TaskItem { .. }, _) | (_, None) => false,
            (_, Some(para)) => !std::ptr::eq(*child, para),
        })
        .collect()
}

/// Lay out a list item's child block level with the markers of a nested list.
///
/// The block is rendered at indent level 0 inside the indented column, because
/// code blocks, tables and quotes take no indent level of their own. Paragraph
/// first-line indent and the heading spacing preference are top-level settings and
/// do not apply inside an item.
fn with_list_item_child_indent(ui: &mut Ui, indent_level: usize, add_block: impl FnOnce(&mut Ui)) {
    let available_width = ui.available_width();
    ui.horizontal(|ui| {
        ui.set_max_width(available_width);
        ui.add_space((indent_level + 1) as f32 * 20.0);
        ui.vertical(add_block);
    });
}

/// Render a thematic break (horizontal rule).
fn render_thematic_break(ui: &mut Ui, colors: &EditorColors) {
    // Base left indent to align with paragraphs and headers
    const BASE_INDENT: f32 = 4.0;

    ui.add_space(4.0); // Vertical spacing above
    ui.horizontal(|ui| {
        ui.add_space(BASE_INDENT); // Horizontal indent
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 0.0, colors.hr);
    });
    ui.add_space(4.0); // Vertical spacing below
}

/// Render a table as an editable widget.
fn render_table(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    session: &mut RenderedEditSession,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
) {
    // Base left indent to align with paragraphs and headers
    const BASE_INDENT: f32 = 4.0;

    // Create a unique ID for this table based on its position
    let table_id = ui.id().with("table").with(node.start_line);

    // Convert EditorColors to WidgetColors for the table widget
    let widget_colors = WidgetColors {
        text: colors.text,
        heading: colors.heading,
        code_bg: colors.code_bg,
        list_marker: colors.list_marker,
        muted: colors.quote_text,
    };

    // Store the table data in egui's memory so it persists across frames
    let preview_locked = crate::markdown::preview_locked_from_ui(ui);
    let mut table_data = if preview_locked {
        TableData::from_node(node)
    } else {
        ui.memory_mut(|mem| {
            mem.data
                .get_temp_mut_or_insert_with(table_id.with("data"), || TableData::from_node(node))
                .clone()
        })
    };

    if preview_locked {
        ui.memory_mut(|mem| {
            mem.data
                .insert_temp(table_id.with("edit_state"), TableEditState::new());
        });
    }

    // Capture available width BEFORE any layout changes
    let table_avail_width = (ui.available_width() - BASE_INDENT).max(100.0);

    let output = EditableTable::new(&mut table_data)
        .font_size(font_size)
        .colors(widget_colors)
        .with_controls(true)
        .with_alignment_controls(true)
        .id(table_id)
        .source_line(node.start_line)
        .max_width(table_avail_width)
        .editor_font(editor_font.clone())
        .show(ui);

    // Sync RenderedEditSession.active with cell focus so cross-block switches commit
    // the table (via the force-commit signal written by commit_session_block) and
    // intra-table movement stays in the table without firing per-cell commits.
    sync_table_cell_session_active(ui, node.start_line, session, source, edit_state, &output);

    // Update stored data if changed
    if output.changed && !preview_locked {
        let ctx = ui.ctx().clone();
        let markdown = output.markdown.clone();
        rendered_commit_undo::record_source_commit(&ctx, source, |source| {
            update_table_in_source(source, node.start_line, node.end_line, &markdown);
        });

        // Mark that something was modified
        let node_id = edit_state.add_node(output.markdown.clone(), node.start_line, node.end_line);
        if let Some(editable) = edit_state.get_node_mut(node_id) {
            editable.modified = true;
        }

        debug!("Table at line {} modified", node.start_line);
    }

    if !preview_locked {
        let editor_id = rendered_editor_id_from_ui(ui);
        let source_epoch = commit_source_epoch_from_ui(ui, editor_id);
        let table_edit_state: TableEditState = ui.memory(|mem| {
            mem.data
                .get_temp(table_id.with("edit_state"))
                .unwrap_or_default()
        });
        persist_rendered_table_widget(
            ui.ctx(),
            editor_id,
            source_epoch,
            node.start_line,
            &table_data,
            &table_edit_state,
        );
    }

    ui.memory_mut(|mem| {
        mem.data.insert_temp(table_id.with("data"), table_data);
    });
}

/// Reconcile `RenderedEditSession.active` with the cell the user is interacting with.
///
/// Behaviour matrix (target cell = `BlockRef::TableCell { table_line, row, col }`):
///
/// | Previous `session.active`                      | New focused cell | Action                                              |
/// |------------------------------------------------|------------------|-----------------------------------------------------|
/// | `Some(target)` (same cell)                     | `Some(target)`   | No-op                                               |
/// | `Some(TableCell{table_line, …})` (intra-table) | `Some(other)`    | Direct assign (no commit; preserves deferred table) |
/// | `Some(other block)` or `None`                  | `Some(cell)`     | `switch_to_ui` (commits previous block via callback)|
/// | any                                            | `None`           | Leave session.active untouched; existing widget-level focus-loss + dismiss path handles commit + clear |
fn sync_table_cell_session_active(
    ui: &mut Ui,
    table_line: usize,
    session: &mut RenderedEditSession,
    source: &mut String,
    edit_state: &mut EditState,
    output: &crate::markdown::widgets::WidgetOutput,
) {
    let Some((row, col)) = output.focused_cell else {
        return;
    };

    let target = BlockRef::TableCell {
        table_line,
        row,
        col,
    };

    if session.active == Some(target) {
        // No transition; keep dismiss flag honest so the table's own click doesn't
        // get treated as an outside click.
        mark_session_active_clicked_if_clicked(ui);
        return;
    }

    let intra_table = matches!(
        session.active,
        Some(BlockRef::TableCell {
            table_line: t,
            ..
        }) if t == table_line
    );

    if intra_table {
        // Movement between cells of the same table — do not run commit_fn for the
        // previous cell (which would set the force-commit signal and falsely flush
        // the whole table mid-navigation). Just update the active pointer.
        log::trace!(
            "session table: intra-table move {:?} -> {:?}",
            session.active,
            target
        );
        session.active = Some(target);
        mark_session_active_clicked_if_clicked(ui);
        return;
    }

    // Cross-block (or cross-table) entry into a table cell. Use switch_to_ui so the
    // previous block (heading, paragraph, …, or a cell of a different table) commits
    // through `commit_session_block`. PendingActivation::default skips focus/cursor
    // requests because EditableTable already manages cell focus.
    log::trace!(
        "session table: cross-block enter {:?} -> {:?}",
        session.active,
        target
    );
    session_switch_to_ui(
        ui,
        session,
        target,
        PendingActivation::default(),
        source,
        edit_state,
    );
    mark_session_active_clicked_if_clicked(ui);
}

/// Record that the active session block was "clicked" this frame so
/// `session_dismiss_if_clicked_outside` does not falsely dismiss while the user is
/// still interacting with the table.
fn mark_session_active_clicked_if_clicked(ui: &mut Ui) {
    if ui.input(|i| i.pointer.any_click()) {
        let key = session_active_clicked_key(ui);
        ui.memory_mut(|mem| {
            mem.data.insert_temp(key, true);
        });
    }
}

/// Update a table in the source markdown.
fn update_table_in_source(
    source: &mut String,
    start_line: usize,
    end_line: usize,
    new_table: &str,
) {
    let ending = LineEnding::detect_from_content(source);
    let lines = LineEnding::split_lines(source);
    if start_line > 0 && start_line <= lines.len() {
        let mut new_lines: Vec<String> = Vec::new();

        // Lines before the table
        for i in 0..(start_line - 1) {
            new_lines.push(lines[i].to_string());
        }

        // The new table content, inside the container its header row sits in
        let prefix = continuation_indent(lines[start_line - 1]);
        for line in new_table.lines() {
            new_lines.push(with_container_prefix(prefix, line));
        }

        // Lines after the table
        for i in end_line..lines.len() {
            new_lines.push(lines[i].to_string());
        }

        *source = ending.join_lines(new_lines);
    }
}

/// Render front matter as a read-only document properties panel.
fn render_front_matter(ui: &mut Ui, colors: &EditorColors, font_size: f32, content: &str) {
    const BASE_INDENT: f32 = 4.0;

    let normalized_content = normalize_front_matter_content(content);
    let fields = parse_frontmatter_fields(normalized_content);
    if fields.is_empty() && !normalized_content.trim().is_empty() {
        render_front_matter_fallback(ui, colors, font_size, normalized_content);
        return;
    }

    let available_width = ui.available_width();
    let card_width = (available_width - BASE_INDENT - 8.0).max(180.0);
    let is_dark = ui.visuals().dark_mode;
    let card_fill = if is_dark {
        Color32::from_rgba_unmultiplied(28, 31, 38, 138)
    } else {
        Color32::from_rgba_unmultiplied(248, 250, 253, 180)
    };
    let card_stroke = if is_dark {
        Color32::from_rgba_unmultiplied(105, 114, 132, 94)
    } else {
        Color32::from_rgba_unmultiplied(190, 200, 216, 125)
    };

    ui.horizontal(|ui| {
        ui.set_max_width(available_width);
        ui.add_space(BASE_INDENT);

        ui.vertical(|ui| {
            ui.set_width(card_width);
            egui::Frame::new()
                .fill(card_fill)
                .stroke(egui::Stroke::new(1.0, card_stroke))
                .inner_margin(egui::Margin::symmetric(16, 12))
                .corner_radius(10)
                .show(ui, |ui| {
                    let inner_width = (card_width - 32.0).max(140.0);
                    ui.set_width(inner_width);
                    ui.horizontal(|ui| {
                        ui.set_width(inner_width);
                        ui.label(
                            RichText::new("Note Properties")
                                .color(colors.text)
                                .size(font_size * 0.96)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let count_text = if fields.len() == 1 {
                                "1 field".to_string()
                            } else {
                                format!("{} fields", fields.len())
                            };
                            ui.label(
                                RichText::new(count_text)
                                    .color(colors.quote_text)
                                    .size(font_size * 0.78),
                            );
                        });
                    });
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);

                    if fields.is_empty() {
                        ui.label(
                            RichText::new("No properties")
                                .color(colors.quote_text)
                                .size(font_size * 0.9)
                                .italics(),
                        );
                    } else {
                        ui.spacing_mut().item_spacing.y = 7.0;
                        for field in &fields {
                            render_front_matter_property_row(
                                ui,
                                colors,
                                font_size,
                                field,
                                inner_width,
                            );
                        }
                    }
                });
        });
    });

    ui.add_space(PARAGRAPH_TRAILING_SPACE_Y);
}

fn render_front_matter_property_row(
    ui: &mut Ui,
    colors: &EditorColors,
    font_size: f32,
    field: &FrontmatterField,
    row_width: f32,
) {
    let key_width = (row_width * 0.32).clamp(72.0, 150.0);
    let value_width = (row_width - key_width - 14.0).max(72.0);

    ui.horizontal(|ui| {
        ui.set_width(row_width);
        ui.add_sized(
            Vec2::new(key_width, 22.0),
            egui::Label::new(
                RichText::new(&field.key)
                    .color(colors.quote_text)
                    .size(font_size * 0.88),
            ),
        );

        ui.vertical(|ui| {
            ui.set_width(value_width);
            ui.horizontal_wrapped(|ui| {
                ui.set_max_width(value_width);
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                render_front_matter_property_value(ui, colors, font_size, &field.value);
            });
        });
    });
}

fn render_front_matter_property_value(
    ui: &mut Ui,
    colors: &EditorColors,
    font_size: f32,
    value: &FrontmatterValue,
) {
    match value {
        FrontmatterValue::String(value) | FrontmatterValue::Number(value) => {
            render_front_matter_text_value(ui, colors, font_size, value);
        }
        FrontmatterValue::Bool(value) => {
            let text = if *value { "true" } else { "false" };
            render_front_matter_pill(ui, colors, font_size, text);
        }
        FrontmatterValue::List(items) => {
            if items.is_empty() {
                render_front_matter_empty_value(ui, colors, font_size);
            } else {
                for item in items {
                    render_front_matter_pill(ui, colors, font_size, item);
                }
            }
        }
        FrontmatterValue::Mapping(raw) => {
            render_front_matter_text_value(ui, colors, font_size, raw);
        }
        FrontmatterValue::Null => {
            render_front_matter_empty_value(ui, colors, font_size);
        }
    }
}

fn render_front_matter_text_value(ui: &mut Ui, colors: &EditorColors, font_size: f32, value: &str) {
    if value.trim().is_empty() {
        render_front_matter_empty_value(ui, colors, font_size);
    } else {
        ui.add(egui::Label::new(
            RichText::new(value)
                .color(colors.text)
                .size(font_size * 0.96),
        ));
    }
}

fn render_front_matter_empty_value(ui: &mut Ui, colors: &EditorColors, font_size: f32) {
    ui.label(
        RichText::new("No value")
            .color(colors.quote_text)
            .size(font_size * 0.9)
            .italics(),
    );
}

fn render_front_matter_pill(ui: &mut Ui, colors: &EditorColors, font_size: f32, text: &str) {
    let is_dark = ui.visuals().dark_mode;
    let fill = if is_dark {
        Color32::from_rgba_unmultiplied(95, 105, 125, 150)
    } else {
        Color32::from_rgba_unmultiplied(220, 230, 245, 210)
    };
    let stroke = if is_dark {
        Color32::from_rgba_unmultiplied(130, 145, 170, 120)
    } else {
        Color32::from_rgba_unmultiplied(175, 190, 220, 170)
    };

    egui::Frame::new()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0, stroke))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .color(colors.text)
                    .size(font_size * 0.88),
            );
        });
}

fn normalize_front_matter_content(content: &str) -> &str {
    let trimmed = content.trim();
    let Some(after_open) = trimmed.strip_prefix("---") else {
        return content;
    };

    let after_open = after_open.trim_start_matches(['\r', '\n']);
    if let Some((yaml, _rest)) = after_open.split_once("\n---") {
        yaml.trim()
    } else if let Some((yaml, _rest)) = after_open.split_once("\r\n---") {
        yaml.trim()
    } else {
        content
    }
}

fn render_front_matter_fallback(ui: &mut Ui, colors: &EditorColors, font_size: f32, content: &str) {
    const BASE_INDENT: f32 = 4.0;

    let available_width = ui.available_width();
    ui.horizontal(|ui| {
        ui.set_max_width(available_width);
        ui.add_space(BASE_INDENT);

        egui::Frame::new()
            .fill(colors.code_bg)
            .inner_margin(8)
            .corner_radius(4)
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Front Matter")
                        .color(colors.quote_text)
                        .font(FontId::monospace(font_size * 0.8))
                        .italics(),
                );
                ui.add(
                    TextEdit::multiline(&mut content.to_string())
                        .code_editor()
                        .font(FontId::monospace(font_size * 0.9))
                        .text_color(colors.code_text)
                        .frame(egui::Frame::NONE)
                        .desired_width(ui.available_width())
                        .interactive(false),
                );
            });
    });
}

/// Render a link as an editable widget with hover menu.
/// Shows a settings icon on hover that opens a popup for editing text/URL.
fn render_link(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    colors: &EditorColors,
    font_size: f32,
    url: &str,
    title: &str,
    link_kind: crate::markdown::parser::MarkdownLinkKind,
) {
    let text = node.text_content();

    // Create a stable ID for this link using position info
    let link_id = egui::Id::new(("link", node.start_line, url));

    // Convert EditorColors to WidgetColors for the link widget
    let widget_colors = WidgetColors {
        text: colors.text,
        heading: colors.link, // Use link color as "heading" for the link widget
        code_bg: colors.code_bg,
        list_marker: colors.list_marker,
        muted: colors.quote_text,
    };

    // Get or create link state from egui's memory
    let mut link_state = ui.memory_mut(|mem| {
        mem.data
            .get_temp_mut_or_insert_with(link_id.with("state"), || {
                RenderedLinkState::from_link_kind(&text, url, link_kind)
            })
            .clone()
    });
    let link_ctx = ui.memory(|mem| {
        mem.data
            .get_temp::<WikilinkContext>(egui::Id::new("wikilink_resolution_context"))
    });

    // Create and show the rendered link widget
    let output = RenderedLinkWidget::new(&mut link_state, title)
        .font_size(font_size)
        .colors(widget_colors)
        .id(link_id)
        .resolution_context(
            link_ctx.as_ref().and_then(|ctx| ctx.current_dir.clone()),
            link_ctx.as_ref().and_then(|ctx| ctx.workspace_root.clone()),
        )
        .show(ui);

    // Update stored state
    ui.memory_mut(|mem| {
        mem.data.insert_temp(link_id.with("state"), link_state);
    });

    // If the link consumed a click, store a flag so parent handlers can skip edit mode
    if output.click_consumed {
        ui.memory_mut(|mem| {
            mem.data
                .insert_temp(egui::Id::new("link_click_consumed_this_frame"), true);
        });
    }

    // Handle changes - update the markdown source
    if output.changed {
        // Update the link in the source
        update_link_in_source(
            source,
            node.start_line,
            node.end_line,
            &text,
            url,
            &output.text,
            &output.url,
            title,
            output.is_autolink,
        );

        // Mark that something was modified in edit state
        let node_id = edit_state.add_node(output.markdown.clone(), node.start_line, node.end_line);
        if let Some(editable) = edit_state.get_node_mut(node_id) {
            editable.modified = true;
        }

        debug!(
            "Link at line {} modified: [{}]({}) -> [{}]({}), is_autolink={}",
            node.start_line, text, url, output.text, output.url, output.is_autolink
        );
    }
}

/// Render a wikilink as a clickable label.
///
/// Wikilinks are rendered as colored, underlined text (like internal links).
/// If a `WikilinkContext` is available in egui memory, the target is checked
/// for existence â€” broken links are styled with a dimmed red color.
/// Clicking navigates to the target file. The target is stored in egui memory
/// and picked up by `MarkdownEditorOutput::wikilink_clicked`.
fn render_wikilink(
    ui: &mut Ui,
    colors: &EditorColors,
    font_size: f32,
    target: &str,
    display: Option<&str>,
) {
    let label_text = display.unwrap_or(target);

    // Check if target file exists (using context stored in egui memory)
    let target_exists = ui
        .memory(|mem| {
            mem.data
                .get_temp::<WikilinkContext>(egui::Id::new("wikilink_resolution_context"))
        })
        .map(|ctx| {
            wikilink_target_exists(
                target,
                ctx.current_dir.as_deref(),
                ctx.workspace_root.as_deref(),
            )
        })
        .unwrap_or(true); // Default to "exists" if no context is available

    // Color: green-ish blue for valid links, dimmed red for broken links
    let wikilink_color = if target_exists {
        Color32::from_rgb(
            colors.link.r().saturating_sub(30),
            colors.link.g(),
            colors.link.b().saturating_add(20).min(255),
        )
    } else {
        // Broken link: dimmed red/orange
        Color32::from_rgb(200, 100, 100)
    };

    let mut rich = RichText::new(label_text)
        .color(wikilink_color)
        .font(FontId::proportional(font_size))
        .underline();

    if !target_exists {
        rich = rich.strikethrough();
    }

    let link_response = ui.add(egui::Label::new(rich).sense(egui::Sense::click()));

    let link_rect = link_response.rect;

    // Hand cursor on hover
    if link_response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    // Use manual pointer check (same pattern as RenderedLinkWidget) because
    // the parent paragraph's ui.interact() call swallows Label::clicked().
    let (primary_released, pointer_pos) =
        ui.input(|i| (i.pointer.primary_released(), i.pointer.interact_pos()));
    let was_clicked = primary_released && pointer_pos.map_or(false, |pos| link_rect.contains(pos));

    // Tooltip showing the target and status
    let tooltip = if !target_exists {
        if display.is_some() {
            format!("[[{}]]\nFile not found", target)
        } else {
            "File not found".to_string()
        }
    } else if display.is_some() {
        format!("[[{}]]\nClick to open", target)
    } else {
        "Click to open".to_string()
    };
    link_response.on_hover_text(tooltip);

    // On click: store target in egui memory for the output to pick up,
    // and also mark click as consumed so parent doesn't enter edit mode
    if was_clicked {
        let target_owned = target.to_string();
        ui.memory_mut(|mem| {
            mem.data
                .insert_temp(egui::Id::new("wikilink_clicked_target"), target_owned);
            mem.data
                .insert_temp(egui::Id::new("link_click_consumed_this_frame"), true);
        });
    }
}

/// Quick check whether a wikilink target can be resolved to an existing file.
/// Used during rendering to style broken links differently.
fn wikilink_target_exists(
    target: &str,
    current_dir: Option<&std::path::Path>,
    workspace_root: Option<&std::path::Path>,
) -> bool {
    let target = target.trim();
    if target.is_empty() {
        return false;
    }

    let check = |dir: &std::path::Path| -> bool {
        let exact = dir.join(target);
        if exact.is_file() {
            return true;
        }
        if !target.to_lowercase().ends_with(".md") {
            let with_md = dir.join(format!("{}.md", target));
            if with_md.is_file() {
                return true;
            }
        }
        false
    };

    if let Some(dir) = current_dir {
        if check(dir) {
            return true;
        }
    }
    if let Some(root) = workspace_root {
        if check(root) {
            return true;
        }
    }
    false
}

fn render_video_embed(
    ui: &mut Ui,
    node: &MarkdownNode,
    info: &crate::markdown::parser::VideoEmbedInfo,
    source: &mut String,
    edit_state: &mut EditState,
    colors: &EditorColors,
    font_size: f32,
) {
    let video_colors = VideoRenderColors {
        text: colors.text,
        link: colors.link,
        frame_border: colors.quote_border,
        frame_bg: colors.code_bg,
    };
    let resize = VideoEmbedResizeContext::new(
        node.start_line,
        !crate::markdown::preview_locked_from_ui(ui),
    );
    if let Some(commit) =
        video_render::render_video_embed(ui, info, &video_colors, font_size, Some(resize))
    {
        if rewrite_video_embed_dimensions(
            source,
            node.start_line,
            info,
            commit.width,
            commit.height,
        ) {
            if !edit_state
                .nodes
                .iter()
                .any(|n| n.start_line == node.start_line)
            {
                edit_state.add_node(info.source_text.clone(), node.start_line, node.end_line);
            }
            mark_line_modified(edit_state, node.start_line);
            ui.ctx().request_repaint();
        }
    }
}

// â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
// Image Rendering
// â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

/// Cached image data stored in egui memory to avoid reloading every frame.
#[derive(Clone)]
struct CachedImageTexture {
    texture: TextureHandle,
    original_width: u32,
    original_height: u32,
}

/// Result of attempting to load an image — either success or a description of the failure.
#[derive(Clone)]
enum ImageLoadResult {
    Loaded(CachedImageTexture),
    Failed {
        msg: String,
        mtime: Option<SystemTime>,
        at: Instant,
    },
}

/// Last `metadata()` snapshot for an image path (throttled to 500 ms).
#[derive(Clone)]
struct ImageMetaSnapshot {
    mtime: Option<SystemTime>,
    len: u64,
    checked_at: Instant,
}

const IMAGE_FAIL_BACKOFF: Duration = Duration::from_secs(2);
const IMAGE_META_THROTTLE: Duration = Duration::from_millis(500);

/// Retry a failed load when the file identity changed or the backoff elapsed.
fn should_retry_failed_image(
    cached_mtime: Option<SystemTime>,
    cached_at: Instant,
    current_mtime: Option<SystemTime>,
    now: Instant,
) -> bool {
    if current_mtime != cached_mtime {
        return true;
    }
    now.saturating_duration_since(cached_at) >= IMAGE_FAIL_BACKOFF
}

fn should_refresh_image_metadata(last_check: Instant, now: Instant) -> bool {
    now.saturating_duration_since(last_check) >= IMAGE_META_THROTTLE
}

/// Run `load` unless a cached failure is still within backoff and the mtime is unchanged.
fn load_image_with_fail_cache<T, F>(
    fail: Option<&ImageLoadResult>,
    current_mtime: Option<SystemTime>,
    now: Instant,
    load: F,
) -> Result<T, ImageLoadResult>
where
    F: FnOnce() -> Result<T, String>,
{
    if let Some(ImageLoadResult::Failed { msg, mtime, at }) = fail {
        if !should_retry_failed_image(*mtime, *at, current_mtime, now) {
            return Err(ImageLoadResult::Failed {
                msg: msg.clone(),
                mtime: *mtime,
                at: *at,
            });
        }
    }
    match load() {
        Ok(value) => Ok(value),
        Err(msg) => Err(ImageLoadResult::Failed {
            msg,
            mtime: current_mtime,
            at: now,
        }),
    }
}

fn image_fail_cache_id(path: &Path) -> egui::Id {
    egui::Id::new("md_image_fail").with(path)
}

fn image_meta_cache_id(path: &Path) -> egui::Id {
    egui::Id::new("md_image_meta").with(path)
}

fn image_texture_cache_id(path: &Path, mtime: Option<SystemTime>, len: u64) -> egui::Id {
    egui::Id::new("md_image_cache").with((path, mtime, len))
}

fn image_identity_throttled(ui: &mut Ui, path: &Path, now: Instant) -> (Option<SystemTime>, u64) {
    let meta_id = image_meta_cache_id(path);
    let cached: Option<ImageMetaSnapshot> = ui.data(|d| d.get_temp(meta_id));
    if let Some(snap) = cached {
        if !should_refresh_image_metadata(snap.checked_at, now) {
            return (snap.mtime, snap.len);
        }
    }
    let (mtime, len) = match std::fs::metadata(path) {
        Ok(meta) => (meta.modified().ok(), meta.len()),
        Err(_) => (None, 0),
    };
    ui.data_mut(|d| {
        d.insert_temp(
            meta_id,
            ImageMetaSnapshot {
                mtime,
                len,
                checked_at: now,
            },
        );
    });
    (mtime, len)
}

/// Resolve an image URL to an absolute path on disk.
///
/// Resolution order:
/// 1. If URL is a web URL (http/https), returns None (not supported).
/// 2. Percent-decode and resolve via [`resolve_local_image_path`] (document dir,
///    workspace root, then bare filename under `assets/`).
fn resolve_image_path(
    url: &str,
    current_dir: Option<&Path>,
    workspace_root: Option<&Path>,
) -> Option<PathBuf> {
    let url = url.trim();
    if url.is_empty() || url.starts_with("http://") || url.starts_with("https://") {
        return None;
    }

    resolve_local_image_path(url, current_dir, workspace_root)
}

/// Load an image from disk, decode it, and create an egui texture.
fn load_image_texture(ctx: &egui::Context, path: &Path) -> Result<CachedImageTexture, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Failed to read: {}", e))?;

    let img = image::load_from_memory(&bytes).map_err(|e| format!("Failed to decode: {}", e))?;

    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();

    let pixels: Vec<Color32> = rgba
        .pixels()
        .map(|p| Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]))
        .collect();

    let color_image = ColorImage {
        size: [width as usize, height as usize],
        source_size: egui::vec2(width as f32, height as f32),
        pixels,
    };

    let texture_name = format!("md_img_{}", path.display());
    let texture = ctx.load_texture(&texture_name, color_image, TextureOptions::LINEAR);

    Ok(CachedImageTexture {
        texture,
        original_width: width,
        original_height: height,
    })
}

/// Render a markdown image node.
///
/// Resolves the image path relative to the current document, loads and caches
/// the texture in egui memory, and renders it scaled to fit the available width.
/// Falls back to showing alt text with a placeholder icon on failure.
fn render_image(
    ui: &mut Ui,
    node: &MarkdownNode,
    colors: &EditorColors,
    font_size: f32,
    url: &str,
    title: &str,
    html_width: Option<u32>,
    html_height: Option<u32>,
) {
    let alt_text = node.text_content();

    // Get file context from egui memory (same context used for wikilinks)
    let wl_ctx: Option<WikilinkContext> = ui.memory(|mem| {
        mem.data
            .get_temp::<WikilinkContext>(egui::Id::new("wikilink_resolution_context"))
    });

    let current_dir = wl_ctx.as_ref().and_then(|c| c.current_dir.as_deref());
    let workspace_root = wl_ctx.as_ref().and_then(|c| c.workspace_root.as_deref());

    // Web URLs: show placeholder with link text
    if url.starts_with("http://") || url.starts_with("https://") {
        render_image_placeholder(ui, colors, font_size, &alt_text, "Web images not supported");
        return;
    }

    let now = Instant::now();
    let resolved_path = resolve_image_path(url, current_dir, workspace_root);

    let Some(resolved) = resolved_path else {
        let hint = if url.is_empty() {
            "No image path"
        } else {
            "Image not found"
        };
        let fail_id = egui::Id::new("md_image_fail").with(("url", url));
        let cached_fail: Option<ImageLoadResult> = ui.data(|d| d.get_temp(fail_id));
        let candidate = unresolved_image_candidate(url, current_dir, workspace_root);
        let current_mtime = candidate
            .as_deref()
            .map(|path| image_identity_throttled(ui, path, now).0)
            .unwrap_or(None);
        match load_image_with_fail_cache(cached_fail.as_ref(), current_mtime, now, || {
            Err::<(), _>(hint.to_string())
        }) {
            Err(fail @ ImageLoadResult::Failed { .. }) => {
                let first_fail = cached_fail.is_none();
                if first_fail {
                    log::warn!("Failed to load image '{}': {}", url, hint);
                }
                ui.data_mut(|d| d.insert_temp(fail_id, fail.clone()));
                if let ImageLoadResult::Failed { msg, .. } = fail {
                    render_image_placeholder(ui, colors, font_size, &alt_text, &msg);
                }
            }
            _ => {
                render_image_placeholder(ui, colors, font_size, &alt_text, hint);
            }
        }
        return;
    };

    let (mtime, len) = image_identity_throttled(ui, &resolved, now);
    let cache_id = image_texture_cache_id(&resolved, mtime, len);
    let fail_id = image_fail_cache_id(&resolved);

    let cached_tex: Option<ImageLoadResult> = ui.data(|d| d.get_temp(cache_id));
    let cached_fail: Option<ImageLoadResult> = ui.data(|d| d.get_temp(fail_id));

    let load_result = if let Some(ImageLoadResult::Loaded(tex)) = cached_tex {
        ImageLoadResult::Loaded(tex)
    } else {
        let had_fail = cached_fail.is_some();
        match load_image_with_fail_cache(cached_fail.as_ref(), mtime, now, || {
            load_image_texture(ui.ctx(), &resolved)
        }) {
            Ok(tex) => {
                let result = ImageLoadResult::Loaded(tex);
                ui.data_mut(|d| d.insert_temp(cache_id, result.clone()));
                result
            }
            Err(fail) => {
                if !had_fail {
                    if let ImageLoadResult::Failed { msg, .. } = &fail {
                        log::warn!("Failed to load image '{}': {}", url, msg);
                    }
                }
                ui.data_mut(|d| d.insert_temp(fail_id, fail.clone()));
                fail
            }
        }
    };

    match load_result {
        ImageLoadResult::Loaded(cached_tex) => {
            let available_width = ui.available_width();
            let orig_w = cached_tex.original_width as f32;
            let orig_h = cached_tex.original_height as f32;

            let (target_w, target_h) = match (html_width, html_height) {
                (Some(w), Some(h)) => (w as f32, h as f32),
                (Some(w), None) if orig_w > 0.0 => {
                    let scale = w as f32 / orig_w;
                    (w as f32, orig_h * scale)
                }
                (None, Some(h)) if orig_h > 0.0 => {
                    let scale = h as f32 / orig_h;
                    (orig_w * scale, h as f32)
                }
                _ => (orig_w, orig_h),
            };

            // Scale to fit available width, maintaining aspect ratio
            let (display_w, display_h) = if target_w > available_width && available_width > 0.0 {
                let scale = available_width / target_w;
                (available_width, target_h * scale)
            } else {
                (target_w, target_h)
            };

            let sized = egui::load::SizedTexture::new(
                cached_tex.texture.id(),
                Vec2::new(display_w, display_h),
            );
            let image_widget = egui::Image::from_texture(sized);
            let response = ui.add(image_widget);

            // Show tooltip with alt text and/or title on hover
            let tooltip = build_image_tooltip(&alt_text, title, url);
            if !tooltip.is_empty() {
                response.on_hover_text(tooltip);
            }
        }
        ImageLoadResult::Failed { msg, .. } => {
            render_image_placeholder(ui, colors, font_size, &alt_text, &msg);
        }
    }
}

/// Best-effort path for a still-missing local image (used to detect mtime appearance).
fn unresolved_image_candidate(
    url: &str,
    current_dir: Option<&Path>,
    workspace_root: Option<&Path>,
) -> Option<PathBuf> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut normalized = trimmed.replace('\\', "/");
    while normalized.starts_with("./") {
        normalized = normalized[2..].to_string();
    }
    if let Some(dir) = current_dir.filter(|d| !d.as_os_str().is_empty()) {
        return Some(dir.join(&normalized));
    }
    if let Some(root) = workspace_root {
        return Some(root.join(&normalized));
    }
    Some(PathBuf::from(normalized))
}

/// Build a tooltip string from alt text, title, and URL.
fn build_image_tooltip(alt_text: &str, title: &str, url: &str) -> String {
    let mut parts = Vec::new();
    if !alt_text.is_empty() {
        parts.push(alt_text.to_string());
    }
    if !title.is_empty() && title != alt_text {
        parts.push(title.to_string());
    }
    if !url.is_empty() {
        parts.push(url.to_string());
    }
    parts.join("\n")
}

/// Render a placeholder for images that couldn't be loaded.
/// Shows an icon and the alt text (or an error hint).
fn render_image_placeholder(
    ui: &mut Ui,
    colors: &EditorColors,
    font_size: f32,
    alt_text: &str,
    hint: &str,
) {
    let frame_color = colors.quote_border;
    let bg_color = colors.code_bg;

    egui::Frame::new()
        .fill(bg_color)
        .stroke(egui::Stroke::new(1.0, frame_color))
        .corner_radius(4)
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                // Image icon
                ui.label(
                    RichText::new("\u{1F5BC}") // ðŸ–¼ framed picture emoji
                        .color(frame_color)
                        .size(font_size * 1.2),
                );

                ui.vertical(|ui| {
                    if !alt_text.is_empty() {
                        ui.label(
                            RichText::new(alt_text)
                                .color(colors.text)
                                .size(font_size)
                                .italics(),
                        );
                    }
                    ui.label(
                        RichText::new(hint)
                            .color(frame_color)
                            .size(font_size * 0.85),
                    );
                });
            });
        });
}

/// Render a GitHub-style `<kbd>` span with boxed monospace styling.
fn render_kbd_span(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    style: TextStyle,
) {
    let border = colors.text.gamma_multiply(0.35);
    egui::Frame::new()
        .fill(colors.code_bg)
        .stroke(Stroke::new(1.0, border))
        .inner_margin(Margin::symmetric(4, 1))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for child in &node.children {
                    render_inline_node(
                        ui,
                        child,
                        source,
                        edit_state,
                        colors,
                        font_size * 0.9,
                        editor_font,
                        style,
                    );
                }
            });
        });
}

/// Render `<sup>` or `<sub>` with smaller type and raised/lowered baseline.
fn render_script_span(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    style: TextStyle,
    superscript: bool,
) {
    let script_size = font_size * 0.75;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for child in &node.children {
            match &child.node_type {
                MarkdownNodeType::Text(text) => {
                    let family =
                        fonts::get_styled_font_family(style.bold, style.italic, editor_font);
                    let mut job = egui::text::LayoutJob::simple(
                        text.clone(),
                        FontId::new(script_size, family),
                        colors.text,
                        f32::INFINITY,
                    );
                    if let Some(section) = job.sections.first_mut() {
                        section.format.valign = if superscript {
                            egui::Align::TOP
                        } else {
                            egui::Align::BOTTOM
                        };
                        if style.strikethrough {
                            section.format.strikethrough = Stroke::new(1.0, colors.text);
                        }
                    }
                    let galley = ui.fonts_mut(|f| f.layout_job(job));
                    ui.add(egui::Label::new(galley).selectable(false));
                }
                _ => {
                    render_inline_node(
                        ui,
                        child,
                        source,
                        edit_state,
                        colors,
                        script_size,
                        editor_font,
                        style,
                    );
                }
            }
        }
    });
}

/// Render inline content with accumulated text styles.
/// This handles nested emphasis like ***bold italic*** by propagating styles through children.
fn render_styled_inline(
    ui: &mut Ui,
    node: &MarkdownNode,
    source: &mut String,
    edit_state: &mut EditState,
    colors: &EditorColors,
    font_size: f32,
    editor_font: &EditorFont,
    style: TextStyle,
) {
    // Render all children with the given style
    for child in &node.children {
        render_inline_node(
            ui,
            child,
            source,
            edit_state,
            colors,
            font_size,
            editor_font,
            style,
        );
    }
}
// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
// Source Synchronization
// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

/// Format a heading back to markdown.
fn format_heading(text: &str, level: HeadingLevel) -> String {
    let prefix = "#".repeat(level as usize);
    format!("{} {}", prefix, text.trim())
}

/// Update a single line in the source.
fn update_source_line(source: &mut String, line: usize, new_content: &str) {
    let ending = LineEnding::detect_from_content(source);
    let mut lines: Vec<String> = LineEnding::split_lines(source)
        .into_iter()
        .map(|s| s.to_string())
        .collect();
    if line > 0 && line <= lines.len() {
        lines[line - 1] = new_content.to_string();
        *source = ending.join_lines(lines);
    }
}

/// 1-indexed source line body (CR stripped); empty when `line` is out of range.
fn source_line_at(source: &str, line: usize) -> &str {
    LineEnding::split_lines(source)
        .into_iter()
        .nth(line.saturating_sub(1))
        .unwrap_or("")
}

/// Byte length of leading indent plus `>` quote markers (and the optional space after each).
fn quote_and_indent_len(line: &str) -> usize {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
        i += 1;
    }
    while i < bytes.len() && bytes[i] == b'>' {
        i += 1;
        if i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
            i += 1;
        }
    }
    i
}

/// Match an optional list/task/ordered marker, including leading indent on `line`.
/// Returns `(prefix_byte_len, content)`.
///
/// `allow_bare` also matches a marker with nothing after it; only a line already
/// known to be a list item's marker line may pass it (a paragraph can read `1.`).
fn match_list_marker(line: &str, allow_bare: bool) -> Option<(usize, &str)> {
    let trimmed = line.trim_start();
    let indent_len = line.len() - trimmed.len();

    let try_marker = |marker: &str| -> Option<(usize, &str)> {
        trimmed
            .strip_prefix(marker)
            .map(|rest| (indent_len + marker.len(), rest))
    };

    if let Some(found) = try_marker("- [x] ") {
        return Some(found);
    }
    if let Some(found) = try_marker("- [ ] ") {
        return Some(found);
    }
    // A tab separates the marker from the content too (`-\t`), and stays in the prefix.
    for marker in ["- ", "* ", "+ ", "-\t", "*\t", "+\t"] {
        if let Some(found) = try_marker(marker) {
            return Some(found);
        }
    }

    let chars: Vec<char> = trimmed.chars().collect();
    let mut i = 0;
    while i < chars.len() && chars[i].is_ascii_digit() {
        i += 1;
    }
    if i > 0
        && i < chars.len()
        && (chars[i] == '.' || chars[i] == ')')
        && i + 1 < chars.len()
        && (chars[i + 1] == ' ' || chars[i + 1] == '\t')
    {
        let marker_bytes: usize = trimmed.chars().take(i + 2).map(|c| c.len_utf8()).sum();
        let prefix_len = indent_len + marker_bytes;
        if prefix_len <= line.len() {
            return Some((prefix_len, &line[prefix_len..]));
        }
    }

    // A marker with nothing after it (`-`, `*`, `+`, `1.`, `1)`) is an empty
    // item; `update_source_range` adds the space when text is typed into it.
    if allow_bare && is_bare_list_marker(trimmed) {
        return Some((line.len(), ""));
    }
    None
}

/// True for a list marker with no trailing space or content: `-`, `*`, `+`, `1.`, `1)`.
fn is_bare_list_marker(s: &str) -> bool {
    match s {
        "-" | "*" | "+" => true,
        _ => {
            let digits = s.trim_end_matches(['.', ')']);
            s.len() == digits.len() + 1
                && (1..=9).contains(&digits.len())
                && digits.bytes().all(|b| b.is_ascii_digit())
        }
    }
}

/// Split a source line into `(indent + '>' markers + optional list marker, content)`.
///
/// Indentation alone is a prefix too: it is what keeps a paragraph or heading inside
/// its list item, so it must not be editable text (deleting it would move the block
/// out of the item) and has to be written back with the block.
fn split_container_prefix(line: &str) -> (&str, &str) {
    split_prefix(line, false)
}

/// [`split_container_prefix`] for a list item's marker line: a bare marker (`-`,
/// `1.`) is the whole prefix of an empty item there.
fn split_list_item_prefix(line: &str) -> (&str, &str) {
    split_prefix(line, true)
}

fn split_prefix(line: &str, allow_bare_marker: bool) -> (&str, &str) {
    let quote_end = quote_and_indent_len(line);
    let saw_quote = line.as_bytes()[..quote_end].contains(&b'>');
    let list_from = if saw_quote { quote_end } else { 0 };

    if let Some((marker_len, content)) = match_list_marker(&line[list_from..], allow_bare_marker) {
        let prefix_end = list_from + marker_len;
        return (&line[..prefix_end], content);
    }

    line.split_at(quote_end)
}

/// Extract the prefix from a markdown line (list marker, indentation, quotes).
/// Returns the prefix and the content separately.
#[cfg(test)]
fn extract_line_prefix(line: &str) -> (&str, &str) {
    split_container_prefix(line)
}

/// Continuation indent for `update_source_range`: quote markers stay; list markers
/// become a two-space hang (replacing "whitespace-only" continuation).
fn continuation_prefix(prefix: &str) -> String {
    let quote_len = quote_and_indent_len(prefix).min(prefix.len());
    let quote_part = &prefix[..quote_len];
    if quote_len < prefix.len() {
        format!("{quote_part}  ")
    } else {
        quote_part.to_string()
    }
}

/// Replace source lines `start_line..=end_line` (1-indexed) with `new_content`
/// (`extract_paragraph_content` / `extract_list_item_content` rows), preserving
/// list markers and prefixes. Returns the number of lines written.
///
/// Exactly that range is replaced, whatever the line count of `new_content`: a
/// longer text inserts lines, a shorter one removes them, and `end_line ==
/// start_line - 1` inserts before `start_line`. `end_line` must therefore be the
/// block's real last line (see `session_block_source_end_line`).
///
/// A continuation row that replaces an existing line of the block keeps that line's
/// own indent and quote markers, so a hard-wrapped block round-trips unchanged; rows
/// beyond the old block get the first line's continuation prefix.
fn update_source_range(
    source: &mut String,
    start_line: usize,
    end_line: usize,
    new_content: &str,
) -> usize {
    replace_source_rows(
        source,
        start_line,
        end_line,
        new_content,
        split_container_prefix,
    )
}

/// [`update_source_range`] for a list item, whose first line may be a bare marker.
fn update_list_item_source_range(
    source: &mut String,
    start_line: usize,
    end_line: usize,
    new_content: &str,
) -> usize {
    replace_source_rows(
        source,
        start_line,
        end_line,
        new_content,
        split_list_item_prefix,
    )
}

fn replace_source_rows(
    source: &mut String,
    start_line: usize,
    end_line: usize,
    new_content: &str,
    split: fn(&str) -> (&str, &str),
) -> usize {
    let ending = LineEnding::detect_from_content(source);
    let lines = LineEnding::split_lines(source);
    if start_line == 0 {
        return 0;
    }
    // Never reach back before the block (`end_line` may be `start_line - 1`).
    let first_kept_after = end_line.max(start_line - 1);

    let mut new_lines: Vec<String> = Vec::new();

    // Lines before the range
    for i in 0..(start_line - 1) {
        if i < lines.len() {
            new_lines.push(lines[i].to_string());
        }
    }

    // Prefix from the original first line when it exists (preserve list/quote markers).
    let original_first_line = lines.get(start_line.saturating_sub(1)).unwrap_or(&"");
    let (prefix, _) = split(original_first_line);

    // The new content - first line gets the original prefix
    let content_lines: Vec<&str> = new_content.lines().collect();
    for (idx, content_line) in content_lines.iter().enumerate() {
        // Indent of the line this continuation row replaces, while still inside the old block.
        let original_indent = (idx > 0 && start_line + idx <= end_line)
            .then(|| lines.get(start_line - 1 + idx))
            .flatten()
            .map(|line| continuation_indent(line));

        if let Some(indent) = original_indent {
            new_lines.push(format!("{}{}", indent, content_line));
        } else if idx == 0 && !prefix.is_empty() {
            // First line: preserve the original prefix. A bare marker (`-`, `1.`)
            // needs a space before text, or `-x` would no longer be a list item.
            let marker = prefix.trim_start_matches(|c: char| c == '>' || c.is_whitespace());
            let sep = if !content_line.is_empty() && is_bare_list_marker(marker) {
                " "
            } else {
                ""
            };
            new_lines.push(format!("{}{}{}", prefix, sep, content_line));
        } else if idx > 0 && !prefix.is_empty() {
            // Continuation: reuse quote markers (not only indent); hang list markers.
            new_lines.push(format!("{}{}", continuation_prefix(prefix), content_line));
        } else {
            new_lines.push(content_line.to_string());
        }
    }

    // Handle empty content case
    if content_lines.is_empty() && !prefix.is_empty() {
        new_lines.push(prefix.to_string());
    }
    let written = new_lines.len() - (start_line - 1).min(lines.len());

    // Lines after the replaced range (0-indexed `first_kept_after` is line `end_line + 1`)
    for i in first_kept_after..lines.len() {
        new_lines.push(lines[i].to_string());
    }

    *source = ending.join_lines(new_lines);
    written
}

/// Update a code block in the source.
fn update_code_block(
    source: &mut String,
    start_line: usize,
    end_line: usize,
    language: &str,
    new_content: &str,
) {
    let ending = LineEnding::detect_from_content(source);
    let lines = LineEnding::split_lines(source);
    if start_line > 0 && end_line <= lines.len() {
        let mut new_lines: Vec<String> = Vec::new();

        // Lines before the code block
        for i in 0..(start_line - 1) {
            new_lines.push(lines[i].to_string());
        }

        // The code block, inside the container its opening fence sits in
        let prefix = lines
            .get(start_line - 1)
            .map_or("", |line| continuation_indent(line));
        new_lines.push(with_container_prefix(prefix, &format!("```{}", language)));
        for content_line in new_content.lines() {
            new_lines.push(with_container_prefix(prefix, content_line));
        }
        new_lines.push(with_container_prefix(prefix, "```"));

        // Lines after the code block
        for i in end_line..lines.len() {
            new_lines.push(lines[i].to_string());
        }

        *source = ending.join_lines(new_lines);
    }
}

/// Update a link in the source markdown.
/// Finds and replaces the old link syntax with the new text and URL.
fn update_link_in_source(
    source: &mut String,
    start_line: usize,
    end_line: usize,
    old_text: &str,
    old_url: &str,
    new_text: &str,
    new_url: &str,
    title: &str,
    is_autolink: bool,
) {
    let ending = LineEnding::detect_from_content(source);
    let lines = LineEnding::split_lines(source);

    // Handle both 0-indexed and 1-indexed line numbers from the parser
    // If start_line is 0, treat it as line 1 (first line)
    let effective_start = if start_line == 0 { 1 } else { start_line };
    let effective_end = if end_line == 0 { 1 } else { end_line };

    if effective_start > 0 && effective_start <= lines.len() {
        let mut new_lines: Vec<String> = Vec::new();

        for (i, line) in lines.iter().enumerate() {
            let line_num = i + 1; // 1-indexed

            if line_num >= effective_start && line_num <= effective_end {
                let modified_line = if is_autolink {
                    // Autolink: just replace the bare URL with new URL (no markdown injection)
                    // This keeps the source clean and doesn't add [text](url) syntax
                    if line.contains(old_url) {
                        line.replace(old_url, new_url)
                    } else {
                        line.to_string()
                    }
                } else {
                    // Regular markdown link syntax
                    // Build the new link
                    let new_link = if title.is_empty() {
                        format!("[{}]({})", new_text, new_url)
                    } else {
                        format!("[{}]({} \"{}\")", new_text, new_url, title)
                    };

                    // Build the old link pattern (could have title or not)
                    let old_link_with_title = format!("[{}]({} \"", old_text, old_url);
                    let old_link_simple = format!("[{}]({})", old_text, old_url);

                    // Try to replace the link
                    if line.contains(&old_link_with_title) {
                        // Has title - need to match the full pattern
                        // Find the end of the title
                        if let Some(start_idx) = line.find(&old_link_with_title) {
                            let after_title_start = start_idx + old_link_with_title.len();
                            if let Some(end_quote_idx) = line[after_title_start..].find("\"") {
                                let end_paren_idx = after_title_start + end_quote_idx + 1;
                                if end_paren_idx < line.len()
                                    && line.chars().nth(end_paren_idx + 1) == Some(')')
                                {
                                    // Found complete link with title
                                    let old_full = &line[start_idx..=end_paren_idx + 1];
                                    line.replace(old_full, &new_link)
                                } else {
                                    line.replace(&old_link_simple, &new_link)
                                }
                            } else {
                                line.replace(&old_link_simple, &new_link)
                            }
                        } else {
                            line.replace(&old_link_simple, &new_link)
                        }
                    } else if line.contains(&old_link_simple) {
                        line.replace(&old_link_simple, &new_link)
                    } else {
                        // Fallback: try partial match on just the URL (for edge cases)
                        let url_pattern = format!("]({})", old_url);
                        let new_url_pattern = format!("]({})", new_url);
                        if line.contains(&url_pattern) && old_text == new_text {
                            // Only URL changed
                            line.replace(&url_pattern, &new_url_pattern)
                        } else if line.contains(old_text) && line.contains(old_url) {
                            // Both present but different format - try more aggressive replacement
                            let text_pattern = format!("[{}]", old_text);
                            let new_text_pattern = format!("[{}]", new_text);
                            line.replace(&text_pattern, &new_text_pattern)
                                .replace(old_url, new_url)
                        } else {
                            line.to_string()
                        }
                    }
                };

                new_lines.push(modified_line);
            } else {
                new_lines.push(line.to_string());
            }
        }

        *source = ending.join_lines(new_lines);
    }
}

/// Rebuild the markdown source from modified nodes.
fn rebuild_markdown(_source: &mut String, edit_state: &EditState, _original: &str) {
    // For now, rely on individual node updates.
    // More sophisticated rebuilding would track all modifications
    // and rebuild the entire document if needed.

    // This function is called after individual updates have been applied,
    // so we just log that a rebuild was triggered.
    debug!(
        "Markdown rebuild completed with {} nodes",
        edit_state.nodes.len()
    );
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
// Utility Functions
// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

/// Convert a character index to (line, column) position.
fn char_index_to_line_col(text: &str, char_index: usize) -> (usize, usize) {
    let mut line = 0;
    let mut col = 0;

    for (i, ch) in text.chars().enumerate() {
        if i >= char_index {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 0;
        } else {
            col += 1;
        }
    }

    (line, col)
}

/// Convert a line number (1-indexed) to character index.
fn line_to_char_index(text: &str, target_line: usize) -> usize {
    if target_line <= 1 {
        return 0;
    }

    let mut current_line = 1;
    for (i, ch) in text.chars().enumerate() {
        if ch == '\n' {
            current_line += 1;
            if current_line >= target_line {
                return i + 1;
            }
        }
    }

    text.len()
}

// â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
// Memory Cleanup
// â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

/// Clean up temporary data stored in egui's memory for the rendered markdown editor.
///
/// This function removes all temp data entries for types used by the rendered editor's
/// interactive widgets (headings, paragraphs, lists, code blocks, tables, etc.). These
/// entries are keyed by UI hierarchy IDs combined with line numbers, and can accumulate
/// when switching between tabs or editing documents with varying numbers of elements.
///
/// Call this function when a tab is closed to free memory that would otherwise persist
/// until the application exits.
///
/// # Types Cleaned
/// - `CodeBlockData` - Code block content and edit state
/// - `MermaidBlockData` - Mermaid diagram source and render state
/// - `TableData` - Table cell contents and structure
/// - `TableEditState` - Table cell focus and navigation state
/// - `RenderedLinkState` - Link edit popup state
///
/// Headings, paragraphs, list items, and formatted variants use the per-tab
/// `RenderedEditSession` and are cleared when the editor's egui id is dropped.
///
/// # Note
/// This performs a blanket cleanup of ALL entries for these types. When multiple tabs
/// are open, this will also clear temp data for the remaining tabs. This is acceptable
/// because:
/// 1. These are temporary edit buffers - content is preserved in the document source
/// 2. The data is lazily recreated when widgets are rendered
/// 3. At most one tab is typically being actively edited
///
/// # Example
/// ```ignore
/// // In tab close handler:
/// self.state.close_tab(index);
/// cleanup_rendered_editor_memory(ctx);
/// ```
pub fn cleanup_rendered_editor_memory(ctx: &egui::Context, tab_id: usize) {
    let editor_id = rendered_session::rendered_editor_id(tab_id);
    ctx.memory_mut(|mem| {
        // Clean up rendered editor widget temp data
        mem.data.remove_by_type::<CodeBlockData>();
        mem.data.remove_by_type::<MermaidBlockData>();
        mem.data.remove_by_type::<TableData>();
        mem.data.remove_by_type::<TableEditState>();
        mem.data.remove_by_type::<RenderedLinkState>();
        mem.data
            .remove::<BlockRef>(editor_id.with("ferrite_rendered_arrow_nav_sel"));
    });

    log::debug!("Cleaned up rendered editor temporary memory");
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
// Tests
// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

#[cfg(test)]
mod tests {
    use super::*;

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
    // EditorMode Tests
    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn test_editor_mode_default() {
        let mode = EditorMode::default();
        assert_eq!(mode, EditorMode::Raw);
    }

    #[test]
    fn test_editor_mode_equality() {
        assert_eq!(EditorMode::Raw, EditorMode::Raw);
        assert_eq!(EditorMode::Rendered, EditorMode::Rendered);
        assert_ne!(EditorMode::Raw, EditorMode::Rendered);
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Find match → source line (#175)
    // ─────────────────────────────────────────────────────────────────────────

    #[test]
    fn test_source_byte_to_line_1indexed_basic() {
        let content = "line1\nline2\nline3\n";
        assert_eq!(source_byte_to_line_1indexed(content, 0), 1);
        assert_eq!(source_byte_to_line_1indexed(content, 6), 2); // start of line2
        assert_eq!(source_byte_to_line_1indexed(content, 7), 2); // mid line2
        assert_eq!(source_byte_to_line_1indexed(content, 12), 3);
        assert_eq!(source_byte_to_line_1indexed(content, content.len()), 4); // after final \n
    }

    #[test]
    fn test_source_byte_to_line_1indexed_no_trailing_newline() {
        let content = "a\nb\nc";
        assert_eq!(source_byte_to_line_1indexed(content, 0), 1);
        assert_eq!(source_byte_to_line_1indexed(content, 2), 2);
        assert_eq!(source_byte_to_line_1indexed(content, 4), 3);
        assert_eq!(source_byte_to_line_1indexed(content, 5), 3);
    }

    #[test]
    fn test_search_match_source_line_current_index() {
        let content = "foo\nbar foo\nbaz";
        // matches at "foo" on line 1 (0..3) and line 2 (8..11)
        let matches = vec![(0, 3), (8, 11)];
        assert_eq!(search_match_source_line(content, &matches, 0), Some(1));
        assert_eq!(search_match_source_line(content, &matches, 1), Some(2));
        assert_eq!(search_match_source_line(content, &matches, 99), None);
        assert_eq!(search_match_source_line(content, &[], 0), None);
    }

    #[test]
    fn test_search_match_source_line_multibyte() {
        // Ensure byte offsets (not char indices) map correctly with multi-byte chars
        let content = "åline\nneedle here\n";
        let needle_start = content.find("needle").expect("needle present");
        let matches = vec![(needle_start, needle_start + "needle".len())];
        assert_eq!(search_match_source_line(content, &matches, 0), Some(2));
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
    // EditorColors Tests
    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn test_dark_theme_colors() {
        let colors = EditorColors::dark();
        assert!(colors.background.r() < 50); // Dark background
        assert!(colors.text.r() > 200); // Light text
    }

    #[test]
    fn test_light_theme_colors() {
        let colors = EditorColors::light();
        assert!(colors.background.r() > 200); // Light background
        assert!(colors.text.r() < 50); // Dark text
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
    // EditState Tests
    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn test_edit_state_new() {
        let state = EditState::new();
        assert!(state.nodes.is_empty());
        assert_eq!(state.next_id, 0);
    }

    #[test]
    fn test_edit_state_add_node() {
        let mut state = EditState::new();
        let id = state.add_node("test".to_string(), 1, 1);
        assert_eq!(id, 0);
        assert_eq!(state.nodes.len(), 1);
        assert_eq!(state.next_id, 1);
    }

    #[test]
    fn test_edit_state_get_node_mut() {
        let mut state = EditState::new();
        let id = state.add_node("test".to_string(), 1, 1);

        let node = state.get_node_mut(id);
        assert!(node.is_some());
        assert_eq!(node.unwrap().text, "test");
    }

    #[test]
    fn test_edit_state_any_modified() {
        let mut state = EditState::new();
        state.add_node("test".to_string(), 1, 1);
        assert!(!state.any_modified());

        if let Some(node) = state.get_node_mut(0) {
            node.modified = true;
        }
        assert!(state.any_modified());
    }

    #[test]
    fn test_edit_state_clear() {
        let mut state = EditState::new();
        state.add_node("test".to_string(), 1, 1);
        state.clear();

        assert!(state.nodes.is_empty());
        assert_eq!(state.next_id, 0);
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
    // TextStyle Tests (for nested emphasis support)
    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn test_text_style_default() {
        let style = TextStyle::new();
        assert!(!style.bold);
        assert!(!style.italic);
        assert!(!style.strikethrough);
    }

    #[test]
    fn test_text_style_with_bold() {
        let style = TextStyle::new().with_bold();
        assert!(style.bold);
        assert!(!style.italic);
        assert!(!style.strikethrough);
    }

    #[test]
    fn test_text_style_with_italic() {
        let style = TextStyle::new().with_italic();
        assert!(!style.bold);
        assert!(style.italic);
        assert!(!style.strikethrough);
    }

    #[test]
    fn test_text_style_with_strikethrough() {
        let style = TextStyle::new().with_strikethrough();
        assert!(!style.bold);
        assert!(!style.italic);
        assert!(style.strikethrough);
    }

    #[test]
    fn test_text_style_bold_and_italic() {
        // Simulates ***bold and italic*** or **_text_**
        let style = TextStyle::new().with_bold().with_italic();
        assert!(style.bold);
        assert!(style.italic);
        assert!(!style.strikethrough);
    }

    #[test]
    fn test_text_style_all_combined() {
        // All three styles combined
        let style = TextStyle::new()
            .with_bold()
            .with_italic()
            .with_strikethrough();
        assert!(style.bold);
        assert!(style.italic);
        assert!(style.strikethrough);
    }

    #[test]
    fn test_text_style_chaining_order_independent() {
        // Order shouldn't matter
        let style1 = TextStyle::new().with_bold().with_italic();
        let style2 = TextStyle::new().with_italic().with_bold();

        assert_eq!(style1.bold, style2.bold);
        assert_eq!(style1.italic, style2.italic);
    }

    #[test]
    fn test_text_style_apply_no_style() {
        let style = TextStyle::new();
        let text = RichText::new("test");
        let _styled = style.apply(text, 14.0, &EditorFont::Inter);
        // Just verify it doesn't panic; visual styling tested via egui
    }

    #[test]
    fn test_text_style_apply_with_styles() {
        let style = TextStyle::new().with_bold().with_italic();
        let text = RichText::new("test");
        let _styled = style.apply(text, 14.0, &EditorFont::Inter);
        // Just verify it doesn't panic; visual styling tested via egui
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
    // Format Heading Tests
    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn test_format_heading_h1() {
        let result = format_heading("Hello World", HeadingLevel::H1);
        assert_eq!(result, "# Hello World");
    }

    #[test]
    fn test_format_heading_h3() {
        let result = format_heading("Test", HeadingLevel::H3);
        assert_eq!(result, "### Test");
    }

    #[test]
    fn test_format_heading_trims_whitespace() {
        let result = format_heading("  Spaced  ", HeadingLevel::H2);
        assert_eq!(result, "## Spaced");
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
    // Source Update Tests
    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn test_update_source_line() {
        let mut source = "Line 1\nLine 2\nLine 3".to_string();
        update_source_line(&mut source, 2, "Modified Line 2");
        assert_eq!(source, "Line 1\nModified Line 2\nLine 3");
    }

    #[test]
    fn test_update_source_line_first() {
        let mut source = "First\nSecond".to_string();
        update_source_line(&mut source, 1, "New First");
        assert_eq!(source, "New First\nSecond");
    }

    #[test]
    fn test_update_source_range() {
        let mut source = "Line 1\nLine 2\nLine 3\nLine 4".to_string();
        update_source_range(&mut source, 2, 3, "New Content");
        assert_eq!(source, "Line 1\nNew Content\nLine 4");
    }

    #[test]
    fn test_update_source_range_preserves_crlf() {
        let mut source = "Line 1\r\nLine 2\r\nLine 3\r\nLine 4".to_string();
        update_source_range(&mut source, 2, 3, "New Content");
        assert_eq!(source, "Line 1\r\nNew Content\r\nLine 4");
        assert!(source.contains("\r\n"));
        assert!(!source.replace("\r\n", "").contains('\n'));
    }

    #[test]
    fn test_update_source_range_preserves_lf() {
        let mut source = "Line 1\nLine 2\nLine 3\nLine 4".to_string();
        update_source_range(&mut source, 2, 3, "New Content");
        assert_eq!(source, "Line 1\nNew Content\nLine 4");
        assert!(!source.contains("\r\n"));
    }

    #[test]
    fn test_update_source_range_preserves_trailing_crlf() {
        // Identity-ish edit must not strip the final CRLF (dirty-from-EOL alone).
        let mut source = "Line 1\r\nLine 2\r\n".to_string();
        update_source_range(&mut source, 1, 1, "Line 1");
        assert_eq!(source, "Line 1\r\nLine 2\r\n");
    }

    #[test]
    fn test_update_source_range_preserves_trailing_lf() {
        let mut source = "Line 1\nLine 2\n".to_string();
        update_source_range(&mut source, 1, 1, "Line 1");
        assert_eq!(source, "Line 1\nLine 2\n");
    }

    #[test]
    fn test_update_code_block_preserves_crlf() {
        let mut source = "before\r\n```rs\r\nold\r\n```\r\nafter".to_string();
        update_code_block(&mut source, 2, 4, "rs", "new();");
        assert_eq!(source, "before\r\n```rs\r\nnew();\r\n```\r\nafter");
    }

    #[test]
    fn test_update_code_block_preserves_trailing_crlf() {
        let mut source = "```rs\r\nold\r\n```\r\n".to_string();
        update_code_block(&mut source, 1, 3, "rs", "new();");
        assert_eq!(source, "```rs\r\nnew();\r\n```\r\n");
    }

    #[test]
    fn test_update_source_range_grow_stale_single_line_end() {
        let mut source = "test".to_string();
        update_source_range(&mut source, 1, 1, "test\ntest2");
        // No existing EOLs → detect uses platform_default (CRLF on Windows).
        let eol = LineEnding::detect_from_content("test").as_str();
        assert_eq!(source, format!("test{eol}test2"));
    }

    #[test]
    fn test_update_source_range_replaces_exactly_the_given_lines() {
        // Growing inserts: the lines after the block are never overwritten.
        let mut source = "test\n\nnext".to_string();
        assert_eq!(update_source_range(&mut source, 1, 1, "test\ntest2"), 2);
        assert_eq!(source, "test\ntest2\n\nnext");
        // Same text over the block's real span: nothing is duplicated.
        assert_eq!(update_source_range(&mut source, 1, 2, "test\ntest2"), 2);
        assert_eq!(source, "test\ntest2\n\nnext");
        // An empty range (`end_line == start_line - 1`) inserts before `start_line`.
        assert_eq!(update_source_range(&mut source, 3, 2, "mid"), 1);
        assert_eq!(source, "test\ntest2\nmid\n\nnext");
        // Empty text removes the block's lines.
        assert_eq!(update_source_range(&mut source, 1, 3, ""), 0);
        assert_eq!(source, "\nnext");
    }

    #[test]
    fn test_update_source_range_shrink_multi_line_block() {
        let mut source = "line1\nline2\nline3\nnext block".to_string();
        update_source_range(&mut source, 1, 3, "line1");
        assert_eq!(source, "line1\nnext block");
    }

    #[test]
    fn test_paragraph_soft_newline_commit_roundtrip() {
        let ctx = egui::Context::default();
        let mut source = "test\n\nnext\n".to_string();
        let mut edit_state = EditState::new();
        edit_state.add_node("test".to_string(), 1, 1);

        let mut state = rendered_session::BlockEditState {
            text: "test\ntest2".to_string(),
            dirty: true,
            ..Default::default()
        };
        write_session_block_to_source(
            &ctx,
            BlockRef::Paragraph { line: 1 },
            &mut state,
            &mut source,
            &mut edit_state,
        );
        let expected = "test\ntest2\n\nnext\n";
        assert_eq!(
            source, expected,
            "the paragraph after the soft break must stay"
        );
        assert_eq!(state.source_rows, Some(2));

        // Re-committing the same buffer replaces the two lines it wrote: no
        // duplicate, with or without the `edit_state` node of this frame.
        let node = edit_state.nodes.iter().find(|n| n.start_line == 1).unwrap();
        assert_eq!(node.end_line, 2);
        for mut edit_state in [edit_state, EditState::new()] {
            write_session_block_to_source(
                &ctx,
                BlockRef::Paragraph { line: 1 },
                &mut state,
                &mut source,
                &mut edit_state,
            );
            assert_eq!(source, expected);
        }
    }

    #[test]
    fn test_update_source_range_preserves_bullet_list() {
        let mut source = "# Header\n- Item 1\n- Item 2".to_string();
        update_source_range(&mut source, 2, 2, "Modified Item");
        assert_eq!(source, "# Header\n- Modified Item\n- Item 2");
    }

    #[test]
    fn test_update_source_range_preserves_ordered_list() {
        let mut source = "# Header\n1. First\n2. Second".to_string();
        update_source_range(&mut source, 2, 2, "Modified First");
        assert_eq!(source, "# Header\n1. Modified First\n2. Second");
    }

    #[test]
    fn test_extract_line_prefix_bullet() {
        let (prefix, content) = extract_line_prefix("- Item text");
        assert_eq!(prefix, "- ");
        assert_eq!(content, "Item text");
    }

    #[test]
    fn test_extract_line_prefix_ordered() {
        let (prefix, content) = extract_line_prefix("1. First item");
        assert_eq!(prefix, "1. ");
        assert_eq!(content, "First item");
    }

    #[test]
    fn test_extract_line_prefix_indented_bullet() {
        let (prefix, content) = extract_line_prefix("  - Nested item");
        assert_eq!(prefix, "  - ");
        assert_eq!(content, "Nested item");
    }

    #[test]
    fn test_extract_line_prefix_task_unchecked() {
        let (prefix, content) = extract_line_prefix("- [ ] Todo item");
        assert_eq!(prefix, "- [ ] ");
        assert_eq!(content, "Todo item");
    }

    #[test]
    fn test_extract_line_prefix_task_checked() {
        let (prefix, content) = extract_line_prefix("- [x] Done item");
        assert_eq!(prefix, "- [x] ");
        assert_eq!(content, "Done item");
    }

    #[test]
    fn test_extract_line_prefix_no_prefix() {
        let (prefix, content) = extract_line_prefix("Regular paragraph");
        assert_eq!(prefix, "");
        assert_eq!(content, "Regular paragraph");
    }

    #[test]
    fn test_extract_line_prefix_blockquote() {
        let (prefix, content) = extract_line_prefix("> Quoted text");
        assert_eq!(prefix, "> ");
        assert_eq!(content, "Quoted text");
    }

    #[test]
    fn test_split_container_prefix_shapes() {
        assert_eq!(split_container_prefix("> "), ("> ", ""));
        assert_eq!(split_container_prefix("> > "), ("> > ", ""));
        assert_eq!(split_container_prefix("  - "), ("  - ", ""));
        assert_eq!(split_container_prefix("> - [ ] "), ("> - [ ] ", ""));
        assert_eq!(split_container_prefix("1. "), ("1. ", ""));
        assert_eq!(split_container_prefix("> ## Sub"), ("> ", "## Sub"));
        assert_eq!(split_container_prefix("> > deep"), ("> > ", "deep"));
        assert_eq!(split_container_prefix("> - item"), ("> - ", "item"));
        assert_eq!(
            split_container_prefix("Regular paragraph"),
            ("", "Regular paragraph")
        );
    }

    #[test]
    fn test_update_source_range_blockquote_continuation() {
        let mut source = "> line one\n> line two\n> other".to_string();
        update_source_range(&mut source, 1, 2, "line onex\nline two");
        assert_eq!(source, "> line onex\n> line two\n> other");
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
    // Char Index Conversion Tests
    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn test_char_index_to_line_col_empty() {
        assert_eq!(char_index_to_line_col("", 0), (0, 0));
    }

    #[test]
    fn test_char_index_to_line_col_single_line() {
        let text = "Hello";
        assert_eq!(char_index_to_line_col(text, 0), (0, 0));
        assert_eq!(char_index_to_line_col(text, 3), (0, 3));
    }

    #[test]
    fn test_char_index_to_line_col_multiline() {
        let text = "Hello\nWorld";
        assert_eq!(char_index_to_line_col(text, 0), (0, 0));
        assert_eq!(char_index_to_line_col(text, 5), (0, 5));
        assert_eq!(char_index_to_line_col(text, 6), (1, 0));
        assert_eq!(char_index_to_line_col(text, 8), (1, 2));
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
    // MarkdownEditor Builder Tests
    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn test_markdown_editor_builder() {
        let mut content = "# Test".to_string();
        let editor = MarkdownEditor::new(&mut content)
            .mode(EditorMode::Rendered)
            .font_size(16.0)
            .word_wrap(false)
            .theme(Theme::Dark);

        assert_eq!(editor.mode, EditorMode::Rendered);
        assert_eq!(editor.font_size, 16.0);
        assert!(!editor.word_wrap);
        assert_eq!(editor.theme, Theme::Dark);
    }

    #[test]
    fn test_markdown_editor_source_epoch_default() {
        let mut content = String::new();
        let editor = MarkdownEditor::new(&mut content);
        assert_eq!(editor.source_epoch, 0);
    }

    #[test]
    fn test_markdown_editor_source_epoch_builder() {
        let mut content = String::new();
        let editor = MarkdownEditor::new(&mut content).source_epoch(7);
        assert_eq!(editor.source_epoch, 7);
    }

    #[test]
    fn test_heading_level_from_source() {
        let source = "# One\n## Two\n### Three\n";
        assert_eq!(heading_level_from_source(source, 1), Some(HeadingLevel::H1));
        assert_eq!(heading_level_from_source(source, 2), Some(HeadingLevel::H2));
        assert_eq!(heading_level_from_source(source, 3), Some(HeadingLevel::H3));
        assert_eq!(
            heading_level_from_source("> ## Sub", 1),
            Some(HeadingLevel::H2)
        );
        // Not a heading line / past the end → None (never an invented H1).
        assert_eq!(heading_level_from_source("plain\n\n", 1), None);
        assert_eq!(heading_level_from_source("plain\n\n", 2), None);
        assert_eq!(heading_level_from_source("plain\n", 9), None);
    }

    /// QA ISS-65: a heading block seeded at line N must not be written once the
    /// source shifted and line N is blank — the commit is skipped, not an H1.
    #[test]
    fn test_stale_heading_commit_into_blank_line_is_skipped() {
        let ctx = egui::Context::default();
        // Simulates `test_copy_and_split_undo.md` after a code-block commit grew
        // the file by one line: the heading moved from line 4 to 5, line 4 is blank.
        let mut source = String::from("text\n\nmore\n\n## What to check\n");
        let before = source.clone();
        let block = BlockRef::Heading {
            line: 4,
            structural: false,
        };
        let mut state = rendered_session::BlockEditState {
            text: "What to check".to_string(),
            dirty: true,
            ..Default::default()
        };
        let mut edit_state = EditState::new();
        write_session_block_to_source(&ctx, block, &mut state, &mut source, &mut edit_state);
        assert_eq!(source, before, "blank line 4 must not become a heading");
    }

    /// QA ISS-68: entering Rendered seeds every heading; the live write-through
    /// must not touch the document when nothing was typed — even for headings
    /// whose plain text differs from the source (inline code, HTML).
    #[test]
    fn test_live_frame_does_not_write_cold_seeded_headings() {
        use crate::markdown::rendered_session::rendered_editor_id;
        use crate::state::Tab;

        let content = "## FC-165b — Auth sequence diagram (`autonumber`)\n\nBody with <kbd>Ctrl</kbd>.\n\n### Press <kbd>Ctrl</kbd>+<kbd>S</kbd>\n";
        let ctx = egui::Context::default();
        let mut tab = Tab::new(7);
        let _ = tab.install_text(content.to_string());
        tab.view_mode = crate::config::ViewMode::Rendered;
        let editor_id = rendered_editor_id(tab.id);
        let epoch = tab.source_epoch();

        // Seed exactly as the render path does (cold seed, not dirty), then make
        // sure a *stale dirty* inactive block is ignored too.
        let mut session = rendered_session::load_for_epoch_ctx(&ctx, editor_id, epoch);
        let doc = cache::get_or_parse(content).expect("parse");
        for node in &doc.root.children {
            if matches!(node.node_type, MarkdownNodeType::Heading { .. }) {
                let block = BlockRef::Heading {
                    line: node.start_line,
                    structural: false,
                };
                session.seed_block_text(block, crate::markdown::parser::heading_plain_text(node));
            }
        }
        assert_eq!(session.blocks.len(), 2);
        for state in session.blocks.values() {
            assert!(!state.dirty, "cold seed must not be dirty");
        }
        rendered_session::save_for_epoch_ctx(&ctx, editor_id, epoch, session);

        let live = apply_rendered_session_live_frame(&ctx, &mut tab);
        assert!(!live.wrote_content, "no user edit → no write-through");
        assert!(tab.document_equals(&content));

        // Inactive-but-dirty block (stale) is never written either.
        let mut session = rendered_session::load_for_epoch_ctx(&ctx, editor_id, epoch);
        session.active = None;
        if let Some(state) = session.blocks.get_mut(&BlockRef::Heading {
            line: 1,
            structural: false,
        }) {
            state.dirty = true;
        }
        rendered_session::save_for_epoch_ctx(&ctx, editor_id, epoch, session);
        let live = apply_rendered_session_live_frame(&ctx, &mut tab);
        assert!(!live.wrote_content);
        assert!(tab.document_equals(&content));
    }

    #[test]
    fn test_rendered_heading_widget_id_stable_under_push_id_epoch_scope() {
        use crate::markdown::rendered_session::{rendered_editor_id, BlockRef};
        use eframe::egui;

        let ctx = egui::Context::default();
        let editor_id = rendered_editor_id(42);
        let mut captured: Vec<egui::Id> = Vec::new();

        for _content in ["# Alpha\n", "# Alpha edited\n"] {
            ctx.run_ui(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show_inside(ctx, |ui| {
                    ui.push_id(editor_id, |ui| {
                        ui.push_id(0u64, |ui| {
                            captured.push(
                                BlockRef::Heading {
                                    line: 1,
                                    structural: false,
                                }
                                .widget_id(ui),
                            );
                        });
                    });
                });
            });
        }

        assert_eq!(captured.len(), 2);
        assert_eq!(captured[0], captured[1]);
    }

    #[test]
    fn test_rendered_heading_widget_id_changes_on_epoch_bump() {
        use crate::markdown::rendered_session::{rendered_editor_id, BlockRef};
        use eframe::egui;

        let ctx = egui::Context::default();
        let editor_id = rendered_editor_id(1);
        let mut ids = Vec::new();

        for epoch in [0u64, 1u64] {
            ctx.run_ui(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show_inside(ctx, |ui| {
                    ui.push_id(editor_id, |ui| {
                        ui.push_id(epoch, |ui| {
                            ids.push(
                                BlockRef::Heading {
                                    line: 1,
                                    structural: false,
                                }
                                .widget_id(ui),
                            );
                        });
                    });
                });
            });
        }

        assert_ne!(ids[0], ids[1]);
    }

    #[test]
    fn link_click_on_list_item_opens_target_and_plain_click_edits() {
        use std::sync::{Arc, Mutex};

        use crate::config::EditorFont;
        use crate::markdown::parser::parse_markdown;
        use crate::markdown::rendered_session::RenderedEditSession;
        use crate::markdown::widgets::{
            formatted_link_hits_id, set_link_open_callback_for_test, ScreenLinkHit,
        };

        struct ClearHook;
        impl Drop for ClearHook {
            fn drop(&mut self) {
                set_link_open_callback_for_test(None);
            }
        }
        let _clear_hook = ClearHook;

        let opened = Arc::new(Mutex::new(Vec::<String>::new()));
        let sink = Arc::clone(&opened);
        set_link_open_callback_for_test(Some(Arc::new(move |dest| {
            sink.lock().expect("open sink").push(dest.to_string());
        })));

        let screen = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(800.0, 600.0),
        ));
        let doc = parse_markdown("- see [docs](https://example.com)\n").expect("markdown");
        let list = doc
            .root
            .children
            .iter()
            .find(|n| matches!(n.node_type, MarkdownNodeType::List { .. }))
            .expect("list");
        let list_type = match &list.node_type {
            MarkdownNodeType::List { list_type, .. } => list_type.clone(),
            _ => unreachable!(),
        };
        let colors = EditorColors::light();

        let run_click = |modifiers: egui::Modifiers| -> (bool, egui::Rect) {
            let ctx = egui::Context::default();
            crate::fonts::setup_fonts_lazy(&ctx);
            let mut content = "- see [docs](https://example.com)\n".to_string();
            let mut session = RenderedEditSession::new();
            let mut edit_state = EditState::new();
            let mut layout_input = egui::RawInput::default();
            layout_input.screen_rect = screen;
            let _ = ctx.run_ui(layout_input, |ctx| {
                egui::CentralPanel::default().show_inside(ctx, |ui| {
                    render_list(
                        ui,
                        list,
                        &mut content,
                        &mut edit_state,
                        &mut session,
                        &colors,
                        14.0,
                        &EditorFont::default(),
                        0,
                        &list_type,
                    );
                });
            });
            let link_rect = ctx
                .memory(|mem| {
                    mem.data
                        .get_temp::<Vec<ScreenLinkHit>>(formatted_link_hits_id())
                })
                .and_then(|hits| {
                    hits.into_iter()
                        .find(|hit| hit.destination == "https://example.com")
                        .map(|hit| hit.rect)
                })
                .expect("list item link rect");
            let pos = link_rect.center();
            let mut raw = egui::RawInput::default();
            raw.screen_rect = screen;
            raw.modifiers = modifiers;
            raw.events.push(egui::Event::PointerMoved(pos));
            raw.events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers,
            });
            raw.events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers,
            });
            let _ = ctx.run_ui(raw, |ctx| {
                egui::CentralPanel::default().show_inside(ctx, |ui| {
                    render_list(
                        ui,
                        list,
                        &mut content,
                        &mut edit_state,
                        &mut session,
                        &colors,
                        14.0,
                        &EditorFont::default(),
                        0,
                        &list_type,
                    );
                });
            });
            (
                session.blocks.values().any(|state| state.formatted_editing),
                link_rect,
            )
        };

        let ctrl = egui::Modifiers {
            ctrl: true,
            ..Default::default()
        };
        let (editing, _) = run_click(ctrl);
        assert!(
            !editing,
            "ctrl+click on the link must not enter source edit"
        );
        assert_eq!(
            opened.lock().expect("open sink").as_slice(),
            ["https://example.com"]
        );

        opened.lock().expect("open sink").clear();
        let (editing, link_rect) = run_click(egui::Modifiers::default());
        assert!(
            editing,
            "plain click enters edit mode; opened={:?} rect={:?}",
            opened.lock().expect("open sink"),
            link_rect
        );
        assert!(opened.lock().expect("open sink").is_empty());
    }

    #[test]
    fn test_markdown_editor_default_values() {
        let mut content = String::new();
        let editor = MarkdownEditor::new(&mut content);

        assert_eq!(editor.mode, EditorMode::Raw);
        assert_eq!(editor.font_size, 14.0);
        assert!(editor.word_wrap);
        assert_eq!(editor.theme, Theme::Light);
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬
    // Link Update Tests
    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn test_update_link_in_source_simple() {
        let mut source = "Check out [Example](https://example.com) for more.".to_string();
        update_link_in_source(
            &mut source,
            1,
            1,
            "Example",
            "https://example.com",
            "New Text",
            "https://new-url.com",
            "",
            false, // not an autolink
        );
        assert_eq!(
            source,
            "Check out [New Text](https://new-url.com) for more."
        );
    }

    #[test]
    fn test_update_link_in_source_text_only() {
        let mut source = "Click [here](https://example.com) now.".to_string();
        update_link_in_source(
            &mut source,
            1,
            1,
            "here",
            "https://example.com",
            "this link",
            "https://example.com",
            "",
            false,
        );
        assert_eq!(source, "Click [this link](https://example.com) now.");
    }

    #[test]
    fn test_update_link_in_source_url_only() {
        let mut source = "Visit [Google](https://google.com) today.".to_string();
        update_link_in_source(
            &mut source,
            1,
            1,
            "Google",
            "https://google.com",
            "Google",
            "https://www.google.com",
            "",
            false,
        );
        assert_eq!(source, "Visit [Google](https://www.google.com) today.");
    }

    #[test]
    fn test_update_link_in_source_multiline() {
        let mut source = "Line 1\n[Link](https://url.com)\nLine 3".to_string();
        update_link_in_source(
            &mut source,
            2,
            2,
            "Link",
            "https://url.com",
            "Updated",
            "https://new.com",
            "",
            false,
        );
        assert_eq!(source, "Line 1\n[Updated](https://new.com)\nLine 3");
    }

    #[test]
    fn test_update_link_in_source_preserves_other_lines() {
        let mut source = "# Header\n\n[Old Link](https://old.com)\n\nParagraph text.".to_string();
        update_link_in_source(
            &mut source,
            3,
            3,
            "Old Link",
            "https://old.com",
            "New Link",
            "https://new.com",
            "",
            false,
        );
        assert_eq!(
            source,
            "# Header\n\n[New Link](https://new.com)\n\nParagraph text."
        );
    }

    #[test]
    fn test_update_link_in_source_multiple_links_same_line() {
        let mut source = "See [A](https://a.com) and [B](https://b.com) here.".to_string();
        // Update only the first link
        update_link_in_source(
            &mut source,
            1,
            1,
            "A",
            "https://a.com",
            "Alpha",
            "https://alpha.com",
            "",
            false,
        );
        assert!(source.contains("[Alpha](https://alpha.com)"));
        assert!(source.contains("[B](https://b.com)")); // B unchanged
    }

    #[test]
    fn test_update_link_in_source_autolink_url_change() {
        // Autolink: bare URL in source - only URL can be edited
        // This should just replace the URL, not inject markdown syntax
        let mut source = "Check out https://example.com for more info.".to_string();
        update_link_in_source(
            &mut source,
            1,
            1,
            "https://example.com",
            "https://example.com",
            "https://new-example.com", // text is ignored for autolinks
            "https://new-example.com",
            "",
            true, // IS an autolink
        );
        // Should just replace the URL, not inject [text](url) syntax
        assert_eq!(source, "Check out https://new-example.com for more info.");
    }

    #[test]
    fn test_update_link_in_source_autolink_preserves_format() {
        // Autolink should never inject markdown syntax
        let mut source = "Visit https://old-url.com today.".to_string();
        update_link_in_source(
            &mut source,
            1,
            1,
            "https://old-url.com",
            "https://old-url.com",
            "https://new-url.com",
            "https://new-url.com",
            "",
            true,
        );
        // Just URL replaced, no markdown syntax added
        assert_eq!(source, "Visit https://new-url.com today.");
    }

    // ─── Regression: consecutive fenced code blocks (issue #129) ────────────
    //
    // Documents the parser-level invariants the rendered-view viewport culling
    // and block-height cache rely on. The actual layout bug — only the first
    // fenced block visible because the inner horizontal `ScrollArea` claimed
    // the full available height (`auto_shrink([false, false])`) — was fixed in
    // `widgets.rs` and `editor.rs` by switching the perpendicular axis to
    // `auto_shrink_y = true`. These tests guard the data the layout depends
    // on so regressions in the AST or per-block source slicing surface early.

    fn consecutive_fenced_doc() -> &'static str {
        "```text\nfirst\nline 2\n```\n\n```python\ndef hello():\n    print(\"hi\")\n```\n\n```rust\nfn main() {}\n```\n"
    }

    #[test]
    fn consecutive_fenced_blocks_parse_as_separate_ast_nodes() {
        let doc = cache::get_or_parse(consecutive_fenced_doc()).expect("markdown parses");
        let code_blocks: Vec<_> = doc
            .root
            .children
            .iter()
            .filter(|n| matches!(n.node_type, MarkdownNodeType::CodeBlock { .. }))
            .collect();
        assert_eq!(
            code_blocks.len(),
            3,
            "three consecutive fenced blocks must parse as three separate AST nodes"
        );
        for b in &code_blocks {
            assert!(
                b.end_line >= b.start_line && b.start_line > 0,
                "block must have a valid 1-indexed line range (got {}..={})",
                b.start_line,
                b.end_line
            );
        }
    }

    #[test]
    fn aligned_single_line_div_inner_paragraph_source_slice() {
        use crate::markdown::parser::{parse_markdown, MarkdownNodeType, TableAlignment};

        let content = "Doc title\n<div align=\"center\">First centered block.</div>\n\n<div align=\"right\">Second block.</div>";
        let doc = parse_markdown(content).unwrap();
        let div1 = &doc.root.children[1];
        let div2 = &doc.root.children[2];
        assert!(matches!(
            div1.node_type,
            MarkdownNodeType::AlignedDiv {
                alignment: TableAlignment::Center
            }
        ));
        let p1 = &div1.children[0];
        let p2 = &div2.children[0];
        assert_eq!(
            extract_paragraph_content(content, p1.start_line, p1.end_line).trim(),
            "First centered block."
        );
        assert_eq!(
            extract_paragraph_content(content, p2.start_line, p2.end_line).trim(),
            "Second block."
        );
        assert!(
            !extract_paragraph_content(content, p1.start_line, p1.end_line).contains("Doc title"),
            "inner paragraph slice must not fall back to document line 1"
        );
    }

    #[test]
    fn block_source_slice_extracts_each_consecutive_block_independently() {
        let content = consecutive_fenced_doc();
        let doc = cache::get_or_parse(content).expect("markdown parses");
        let offsets = line_start_byte_offsets(content);

        let blocks: Vec<_> = doc.root.children.iter().collect();
        assert_eq!(blocks.len(), 3);

        let s1 = block_source_slice(content, &offsets, blocks[0].start_line, blocks[0].end_line);
        let s2 = block_source_slice(content, &offsets, blocks[1].start_line, blocks[1].end_line);
        let s3 = block_source_slice(content, &offsets, blocks[2].start_line, blocks[2].end_line);

        // Each block's source must contain its own fence language and not bleed
        // into the next block's content. Distinct sources keep the per-block
        // height cache (`cache::get_block_height`) keyed independently.
        assert!(s1.contains("```text"));
        assert!(s1.contains("first"));
        assert!(!s1.contains("def hello"));

        assert!(s2.contains("```python"));
        assert!(s2.contains("def hello"));
        assert!(!s2.contains("fn main"));

        assert!(s3.contains("```rust"));
        assert!(s3.contains("fn main"));
        assert!(!s3.contains("def hello"));
    }

    #[test]
    fn estimate_block_height_is_finite_and_positive_for_each_block() {
        let doc = cache::get_or_parse(consecutive_fenced_doc()).expect("markdown parses");
        for b in &doc.root.children {
            let h = estimate_block_height(b.start_line, b.end_line);
            assert!(
                h.is_finite() && h > 0.0,
                "estimate must be finite > 0 (block {}..={} → {})",
                b.start_line,
                b.end_line,
                h
            );
            // Heuristic must scale with line count, never collapse to a single
            // line (otherwise viewport culling would think the block is too
            // small to be visible and skip rendering it).
            let lines = b.end_line.saturating_sub(b.start_line) + 1;
            assert!(
                h >= ESTIMATED_LINE_HEIGHT_PX * lines as f32,
                "estimate must reflect block line count"
            );
        }
    }

    #[test]
    fn block_height_cache_keys_distinguish_consecutive_blocks() {
        // The per-block height cache hashes the block's source slice. Two
        // consecutive but textually different code blocks must hash to
        // different keys, otherwise the cache could pollute one block's
        // measured height with another's and the culling state would place
        // them at incorrect Y positions.
        let content = consecutive_fenced_doc();
        let offsets = line_start_byte_offsets(content);
        let doc = cache::get_or_parse(content).expect("markdown parses");
        let rp = cache::render_params_hash(800.0, 14.0);

        let _lock = cache::block_height_cache_test_lock();
        cache::clear_block_height_cache();
        for (i, b) in doc.root.children.iter().enumerate() {
            let s = block_source_slice(content, &offsets, b.start_line, b.end_line);
            // Use distinct, recognisable heights so a key collision would be
            // visible in the assertion below.
            cache::insert_block_height(s, rp, 100.0 + i as f32);
        }
        for (i, b) in doc.root.children.iter().enumerate() {
            let s = block_source_slice(content, &offsets, b.start_line, b.end_line);
            assert_eq!(
                cache::get_block_height(s, rp),
                Some(100.0 + i as f32),
                "block {} key collided with another block's cached height",
                i
            );
        }
    }

    #[test]
    fn test_flush_rendered_edit_session_commits_dirty_paragraph() {
        use crate::config::ViewMode;
        use crate::markdown::rendered_session::{
            rendered_editor_id, BlockRef, RenderedEditSession,
        };
        use crate::state::Tab;

        let ctx = egui::Context::default();
        crate::fonts::setup_fonts_lazy(&ctx);

        let mut tab = Tab::new(42);
        let _ = tab.install_text("hello".to_string());
        tab.view_mode = ViewMode::Rendered;

        let editor_id = rendered_editor_id(tab.id);
        let mut session = RenderedEditSession::new();
        let block = BlockRef::Paragraph { line: 1 };
        session.on_text_changed(block, "hello world".to_string());
        session.active = Some(block);
        rendered_session::save_for_epoch_ctx(&ctx, editor_id, tab.source_epoch(), session);

        assert!(flush_rendered_edit_session(&ctx, &mut tab));
        assert!(tab.document_equals("hello world"));

        let reloaded = rendered_session::load_for_epoch_ctx(&ctx, editor_id, tab.source_epoch());
        assert!(!reloaded.blocks.get(&block).map(|s| s.dirty).unwrap_or(true));
    }

    #[test]
    fn save_includes_paragraph_session_edit_without_blur() {
        use crate::config::{Settings, ViewMode};
        use crate::state::AppState;

        let ctx = egui::Context::default();
        crate::fonts::setup_fonts_lazy(&ctx);

        let temp_file =
            std::env::temp_dir().join(format!("ferrite_test_para_save_{}.md", std::process::id()));
        std::fs::write(&temp_file, "hello").expect("write temp file");

        let mut state = AppState::with_settings(Settings::default());
        assert!(matches!(
            state.open_file_with_focus(temp_file.clone(), true, None, None),
            crate::state::OpenResult::OpenedTab(_)
        ));

        let tab_id = state.active_tab().expect("tab").id;
        {
            let tab = state.active_tab_mut().expect("tab");
            tab.view_mode = ViewMode::Raw;
            let editor_id = rendered_session::rendered_editor_id(tab_id);
            let mut session = RenderedEditSession::new();
            let block = BlockRef::Paragraph { line: 1 };
            session.on_text_changed(block, "hello world".to_string());
            session.active = Some(block);
            rendered_session::save_for_epoch_ctx(&ctx, editor_id, tab.source_epoch(), session);
        }

        {
            let tab = state.active_tab_mut().expect("tab");
            assert!(commit_pending_rendered_edits_for_tab(&ctx, tab));
        }
        {
            let tab = state.active_tab().expect("tab");
            assert!(
                tab.materialize_text().contains("hello world"),
                "rendered commit must land in the rope"
            );
            assert!(
                tab.resident_document_string_bytes() < 64,
                "rendered commit must not keep a parallel document string"
            );
        }
        state.save_active_tab().expect("save");

        let disk = std::fs::read_to_string(&temp_file).expect("read saved file");
        let _ = std::fs::remove_file(&temp_file);
        assert!(
            disk.contains("hello world"),
            "expected edited paragraph on disk, got: {disk:?}"
        );
    }

    #[test]
    fn save_includes_table_cell_edit_without_blur() {
        use crate::config::Settings;
        use crate::state::AppState;

        let ctx = egui::Context::default();
        crate::fonts::setup_fonts_lazy(&ctx);

        let temp_file =
            std::env::temp_dir().join(format!("ferrite_test_table_save_{}.md", std::process::id()));
        let source = "| H |\n|---|\n| More |\n";
        std::fs::write(&temp_file, source).expect("write temp file");

        let mut state = AppState::with_settings(Settings::default());
        assert!(matches!(
            state.open_file_with_focus(temp_file.clone(), true, None, None),
            crate::state::OpenResult::OpenedTab(_)
        ));

        let (tab_id, table_line, epoch, mut table) = {
            let tab = state.active_tab().expect("tab");
            let doc = cache::get_or_parse(&tab.materialize_text()).expect("parse");
            let table_node = doc
                .root
                .children
                .iter()
                .find(|n| matches!(n.node_type, MarkdownNodeType::Table { .. }))
                .expect("table node");
            let mut table = TableData::from_node(table_node);
            table.rows[1][0].text = "MorXe".to_string();
            (tab.id, table_node.start_line, tab.source_epoch(), table)
        };

        let editor_id = rendered_session::rendered_editor_id(tab_id);
        let key = rendered_session::persist_table_key(editor_id, epoch, table_line);
        let mut edit_state = TableEditState::default();
        edit_state.content_modified = true;
        ctx.data_mut(|d| {
            d.insert_temp(key.with("data"), table);
            d.insert_temp(key.with("edit_state"), edit_state);
        });

        {
            let tab = state.active_tab_mut().expect("tab");
            assert!(commit_pending_rendered_edits_for_tab(&ctx, tab));
        }
        state.save_active_tab().expect("save");

        let disk = std::fs::read_to_string(&temp_file).expect("read saved file");
        let _ = std::fs::remove_file(&temp_file);
        assert!(
            disk.contains("MorXe"),
            "expected edited cell on disk, got: {disk:?}"
        );
    }

    #[test]
    fn remember_arrow_nav_sel_does_not_reenter_context_lock() {
        // QA ISS-1: `remember_arrow_nav_sel` used to call `arrow_nav_sel_key(ui)`
        // (which reads egui memory) from inside `ui.memory_mut`, self-deadlocking
        // the UI thread. In debug builds egui's lock panics after 10 s instead of
        // hanging, so this test fails loudly if the nesting ever comes back.
        use crate::markdown::rendered_session::BlockRef;

        let ctx = egui::Context::default();
        let block = BlockRef::Paragraph { line: 3 };
        let _ = ctx.run_ui(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.memory_mut(|mem| {
                    mem.data
                        .insert_temp(egui::Id::new("ferrite.rendered_editor_id"), ui.id());
                });
                remember_arrow_nav_sel(ui, block);
                let stored = ui.memory(|m| m.data.get_temp::<BlockRef>(arrow_nav_sel_key(ui)));
                assert_eq!(stored, Some(block));
            });
        });
    }

    #[test]
    fn rendered_line_mappings_sorted_when_culled_past_first_screen() {
        // The culled render paths push visible blocks first and off-screen blocks
        // afterwards. `SyncScrollState` binary-searches the mappings by
        // `start_line`, so an unsorted vector silently produced wrong split-view
        // sync targets whenever the preview was scrolled past the first screen.
        let ctx = egui::Context::default();
        crate::fonts::setup_fonts_lazy(&ctx);

        let mut content = String::new();
        for i in 0..200 {
            content.push_str(&format!("## Heading {i}\n\nParagraph {i} with text.\n\n"));
        }

        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 300.0),
            )),
            ..Default::default()
        };

        let mut mappings: Vec<LineMapping> = Vec::new();
        let mut scroll_offset = 0.0_f32;
        // Early frames measure block heights; later frames scroll deep so that
        // culling has blocks both before and after the visible window.
        for frame in 0..6 {
            let _ = ctx.run_ui(raw_input.clone(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut c = content.clone();
                    let mut ed = MarkdownEditor::new(&mut c)
                        .mode(EditorMode::Rendered)
                        .id(egui::Id::new("line_mapping_sort_test"));
                    if frame >= 2 {
                        ed = ed.pending_scroll_offset(Some(4000.0));
                    }
                    let out = ed.show(ui);
                    mappings = out.line_mappings;
                    scroll_offset = out.scroll_offset;
                });
            });
        }

        assert!(
            scroll_offset > 300.0,
            "preview did not scroll past the first screen"
        );
        assert!(mappings.len() > 10, "expected one mapping per block");
        assert!(
            mappings
                .windows(2)
                .all(|w| w[0].start_line <= w[1].start_line),
            "line mappings must be sorted by start_line for binary search"
        );
        assert_eq!(mappings[0].start_line, 1);
    }

    #[test]
    fn locked_preview_arrow_scroll_target_steps_and_clamps() {
        // One press down / up moves one step.
        assert_eq!(
            locked_preview_arrow_scroll_target(100.0, 1, 42.0, 1000.0),
            Some(142.0)
        );
        assert_eq!(
            locked_preview_arrow_scroll_target(100.0, -1, 42.0, 1000.0),
            Some(58.0)
        );
        // Clamped to the document edges.
        assert_eq!(
            locked_preview_arrow_scroll_target(20.0, -1, 42.0, 1000.0),
            Some(0.0)
        );
        assert_eq!(
            locked_preview_arrow_scroll_target(990.0, 2, 42.0, 1000.0),
            Some(1000.0)
        );
        // No press, already at the edge, or content shorter than the viewport: stay put.
        assert_eq!(
            locked_preview_arrow_scroll_target(100.0, 0, 42.0, 1000.0),
            None
        );
        assert_eq!(
            locked_preview_arrow_scroll_target(0.0, -1, 42.0, 1000.0),
            None
        );
        assert_eq!(
            locked_preview_arrow_scroll_target(0.0, 1, 42.0, -50.0),
            None
        );
    }

    #[test]
    fn locked_preview_arrow_keys_scroll_the_view() {
        // QA ISS-76: under preview lock ArrowDown used to target the first block
        // of the document (no anchor), yanking the view to the top with nothing
        // visible to show for it. It now scrolls the read-only preview by a step.
        const FONT_SIZE: f32 = 14.0;
        let step = FONT_SIZE * LOCKED_PREVIEW_ARROW_SCROLL_LINES;

        let ctx = egui::Context::default();
        crate::fonts::setup_fonts_lazy(&ctx);

        let mut content = String::new();
        for i in 0..200 {
            content.push_str(&format!("## Heading {i}\n\nParagraph {i} with text.\n\n"));
        }

        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 300.0));
        // Pointer rests over the preview, as it does after the tester's click.
        let frame_input = |key: Option<Key>| {
            let mut events = vec![egui::Event::PointerMoved(screen.center())];
            if let Some(key) = key {
                events.push(egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            }
        };

        let run_frame = |key: Option<Key>, pending_scroll: Option<f32>| -> f32 {
            let mut scroll_offset = 0.0_f32;
            let _ = ctx.run_ui(frame_input(key), |ctx| {
                egui::CentralPanel::default().show_inside(ctx, |ui| {
                    let mut c = content.clone();
                    let out = MarkdownEditor::new(&mut c)
                        .mode(EditorMode::Rendered)
                        .font_size(FONT_SIZE)
                        .preview_locked(true)
                        .pending_scroll_offset(pending_scroll)
                        .id(egui::Id::new("locked_arrow_scroll_test"))
                        .show(ui);
                    assert!(!out.changed, "a locked preview must never edit the source");
                    scroll_offset = out.scroll_offset;
                });
            });
            scroll_offset
        };

        // Measure block heights, scroll into the document, then let layout settle.
        for frame in 0..8 {
            run_frame(None, (2..4).contains(&frame).then_some(2000.0));
        }
        let before = run_frame(None, None);
        assert!(
            before > 300.0,
            "preview did not scroll past the first screen"
        );

        // The press is applied on the following frame (nav scroll target).
        run_frame(Some(Key::ArrowDown), None);
        let after_down = run_frame(None, None);
        assert!(
            (after_down - (before + step)).abs() < 1.0,
            "ArrowDown should scroll one step down: before={before}, after={after_down}"
        );

        run_frame(Some(Key::ArrowUp), None);
        run_frame(Some(Key::ArrowUp), None);
        let after_up = run_frame(None, None);
        assert!(
            (after_up - (before - step)).abs() < 1.0,
            "two ArrowUp presses should end one step above the start: before={before}, after={after_up}"
        );
    }

    #[test]
    fn seed_session_block_text_full_multiline_paragraph_without_edit_state() {
        use crate::markdown::rendered_session::{BlockRef, RenderedEditSession};

        // Arrow-nav can target blocks outside the culled viewport, where
        // edit_state has no node for the line. Seeding must still resolve the
        // paragraph's full span from the parsed doc — the old line-based
        // fallback seeded only the first line, and a later commit replaced the
        // whole block span with that truncated text (data loss).
        let source = "# heading\n\npara line one\npara line two\npara line three";
        let mut session = RenderedEditSession::new();
        let block = BlockRef::Paragraph { line: 3 };
        seed_session_block_text(&mut session, block, source, &EditState::new());

        let state = session.blocks.get(&block).expect("block seeded");
        assert_eq!(state.text, "para line one\npara line two\npara line three");
        assert!(!state.dirty);
    }

    #[test]
    fn seed_session_block_text_heading_with_literal_hash() {
        use crate::markdown::rendered_session::{BlockRef, RenderedEditSession};

        // Old seed used trim_start_matches('#') on the raw line, which also
        // stripped a literal '#' at the start of the heading text.
        let source = "intro\n\n## #1 issue";
        let mut session = RenderedEditSession::new();
        let block = BlockRef::Heading {
            line: 3,
            structural: false,
        };
        seed_session_block_text(&mut session, block, source, &EditState::new());

        let state = session.blocks.get(&block).expect("block seeded");
        assert_eq!(state.text, "#1 issue");
    }

    #[test]
    fn rendered_caret_source_position_heading_skips_atx_marker() {
        use crate::markdown::rendered_session::BlockRef;

        // QA ISS-77: the status bar stayed at "Ln 1, Col 1" in Rendered mode.
        let source = "intro\n\n## Section 1\n\nbody";
        let block = BlockRef::Heading {
            line: 3,
            structural: false,
        };
        assert_eq!(
            rendered_caret_source_position(source, block, "Section 1", 0),
            Some((2, 3))
        );
        assert_eq!(
            rendered_caret_source_position(source, block, "Section 1", 4),
            Some((2, 7))
        );
    }

    #[test]
    fn rendered_caret_source_position_multiline_paragraph_rows_map_to_source_lines() {
        use crate::markdown::rendered_session::BlockRef;

        let source = "# h\n\nline one\nline two\nline three";
        let text = "line one\nline two\nline three";
        let block = BlockRef::Paragraph { line: 3 };
        // Caret after "lin" on the second buffer row.
        assert_eq!(
            rendered_caret_source_position(source, block, text, 12),
            Some((3, 3))
        );
        // Caret at the very end of the buffer.
        assert_eq!(
            rendered_caret_source_position(source, block, text, text.chars().count()),
            Some((4, 10))
        );
        // A caret index past the buffer clamps to its end.
        assert_eq!(
            rendered_caret_source_position(source, block, text, 999),
            Some((4, 10))
        );
    }

    #[test]
    fn rendered_caret_source_position_adds_list_and_quote_prefix() {
        use crate::markdown::rendered_session::BlockRef;

        let list = "- alpha\n- beta";
        assert_eq!(
            rendered_caret_source_position(
                list,
                BlockRef::ListItem { line: 2, item: 1 },
                "beta",
                2
            ),
            Some((1, 4))
        );

        let quote = "> quoted one\n> quoted two";
        let formatted = BlockRef::FormattedParagraph {
            line: 1,
            structural: false,
        };
        // Second buffer row, one char in: after "> q" on source line 2.
        assert_eq!(
            rendered_caret_source_position(quote, formatted, "quoted one\nquoted two", 12),
            Some((1, 3))
        );
    }

    #[test]
    fn rendered_caret_source_position_counts_columns_in_chars() {
        use crate::markdown::rendered_session::BlockRef;

        let source = "## Åäö title";
        let block = BlockRef::Heading {
            line: 1,
            structural: false,
        };
        assert_eq!(
            rendered_caret_source_position(source, block, "Åäö title", 3),
            Some((0, 6))
        );
    }

    #[test]
    fn rendered_caret_source_position_none_for_table_and_code_blocks() {
        use crate::markdown::rendered_session::BlockRef;

        let source = "| a |\n|---|\n| b |\n\n```\ncode\n```";
        let cell = BlockRef::TableCell {
            table_line: 1,
            row: 1,
            col: 0,
        };
        let code = BlockRef::CodeBlock {
            start_line: 5,
            end_line: 7,
        };
        assert_eq!(rendered_caret_source_position(source, cell, "b", 1), None);
        assert_eq!(
            rendered_caret_source_position(source, code, "code", 2),
            None
        );
    }

    #[test]
    fn rendered_session_caret_position_reads_active_block_text_edit_state() {
        use crate::markdown::rendered_session::{BlockRef, RenderedEditSession};

        let source = "intro\n\nline one\nline two";
        let block = BlockRef::Paragraph { line: 3 };
        let ctx = egui::Context::default();
        let _ = ctx.run_ui(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show_inside(ctx, |ui| {
                let mut session = RenderedEditSession::new();
                session.on_text_changed(block, "line one\nline two".to_string());

                // No block in edit: the caller keeps its last status-bar position.
                assert_eq!(rendered_session_caret_position(ui, &session, source), None);

                session.active = Some(block);
                let mut state = egui::text_edit::TextEditState::default();
                state
                    .cursor
                    .set_char_range(Some(egui::text::CCursorRange::one(
                        egui::text::CCursor::new(13),
                    )));
                state.store(ui.ctx(), block.widget_id(ui));

                assert_eq!(
                    rendered_session_caret_position(ui, &session, source),
                    Some((3, 4))
                );
            });
        });
    }

    #[test]
    fn seed_session_block_text_line_one_paragraph_not_whole_document() {
        use crate::markdown::rendered_session::{BlockRef, RenderedEditSession};

        // Line-1 blocks must not accidentally resolve to the Document root
        // node (which also starts at line 1) and seed the entire file.
        let source = "first para\n\nsecond para";
        let mut session = RenderedEditSession::new();
        let block = BlockRef::Paragraph { line: 1 };
        seed_session_block_text(&mut session, block, source, &EditState::new());

        let state = session.blocks.get(&block).expect("block seeded");
        assert_eq!(state.text, "first para");
    }

    #[test]
    fn seed_session_block_text_blockquote_heading_not_container_text() {
        use crate::markdown::rendered_session::{BlockRef, RenderedEditSession};

        // A BlockQuote shares its start line with its first child; a
        // positional search resolved the container and seeded the heading
        // with the quote's concatenated text ("Titlebody text"), which a
        // later commit wrote over line 1 (data corruption).
        let source = "> # Title\n> body text";
        let mut session = RenderedEditSession::new();
        let block = BlockRef::Heading {
            line: 1,
            structural: false,
        };
        seed_session_block_text(&mut session, block, source, &EditState::new());

        let state = session.blocks.get(&block).expect("block seeded");
        assert_eq!(state.text, "Title");
    }

    #[test]
    fn seed_session_block_text_blockquote_paragraph_not_container_span() {
        use crate::markdown::rendered_session::{BlockRef, RenderedEditSession};

        // Same class as above for paragraphs: the first quoted paragraph must
        // seed its own span with the container prefix stripped (matching the
        // render path's `extract_paragraph_content` seed), not the whole
        // blockquote's concatenated text.
        let source = "> quoted one\n>\n> quoted two";
        let mut session = RenderedEditSession::new();
        let block = BlockRef::Paragraph { line: 1 };
        seed_session_block_text(&mut session, block, source, &EditState::new());

        let state = session.blocks.get(&block).expect("block seeded");
        assert_eq!(state.text, "quoted one");
    }

    #[test]
    fn seed_edit_state_blockquote_heading_resolves_heading_node() {
        use crate::markdown::cache;
        use crate::markdown::rendered_session::BlockRef;

        // Flush-path seeding must resolve the Heading node inside the quote,
        // not the BlockQuote container (whole-quote span + merged text).
        let source = "> # Title\n> body text";
        let doc = cache::get_or_parse(source).expect("parse");
        let mut edit_state = EditState::new();
        let block = BlockRef::Heading {
            line: 1,
            structural: false,
        };
        seed_edit_state_for_active_block(&mut edit_state, &doc, block, source);

        assert_eq!(edit_state.nodes.len(), 1);
        let node = &edit_state.nodes[0];
        assert_eq!(node.text, "Title");
        assert_eq!((node.start_line, node.end_line), (1, 1));
    }

    fn seed_mutate_commit(source: &str, block: BlockRef) -> (String, String) {
        use crate::markdown::cache;
        use crate::markdown::rendered_session::RenderedEditSession;

        let ctx = egui::Context::default();
        let mut source = source.to_string();
        let mut session = RenderedEditSession::new();
        let mut edit_state = EditState::new();
        if let Ok(doc) = cache::get_or_parse(&source) {
            seed_edit_state_for_active_block(&mut edit_state, &doc, block, &source);
        }
        seed_session_block_text(&mut session, block, &source, &edit_state);
        let seeded = session
            .blocks
            .get(&block)
            .expect("block seeded")
            .text
            .clone();
        let mut state = session.blocks.get(&block).unwrap().clone();
        state.text = format!("{}x", state.text);
        state.dirty = true;
        write_session_block_to_source(&ctx, block, &mut state, &mut source, &mut edit_state);
        (seeded, source)
    }

    #[test]
    fn roundtrip_blockquote_heading_keeps_prefix_and_level() {
        use crate::markdown::rendered_session::BlockRef;

        let (seeded, committed) = seed_mutate_commit(
            "> ## Sub",
            BlockRef::Heading {
                line: 1,
                structural: false,
            },
        );
        assert_eq!(seeded, "Sub");
        assert_eq!(committed, "> ## Subx");
    }

    #[test]
    fn roundtrip_blockquote_first_paragraph_does_not_double_prefix() {
        use crate::markdown::rendered_session::BlockRef;

        let (seeded, committed) = seed_mutate_commit(
            "> quoted one\n>\n> quoted two",
            BlockRef::Paragraph { line: 1 },
        );
        assert_eq!(seeded, "quoted one");
        assert_eq!(committed, "> quoted onex\n>\n> quoted two");
    }

    #[test]
    fn roundtrip_callout_body_keeps_note_marker() {
        use crate::markdown::rendered_session::BlockRef;

        let source = "> [!NOTE]\n> body";
        let (seeded, committed) = seed_mutate_commit(source, BlockRef::Paragraph { line: 1 });
        assert!(
            seeded.contains("body"),
            "callout body seed should include body text, got {seeded:?}"
        );
        assert_eq!(committed, "> [!NOTE]\n> bodyx");
    }

    #[test]
    fn roundtrip_nested_blockquote_paragraph() {
        use crate::markdown::rendered_session::BlockRef;

        let (seeded, committed) = seed_mutate_commit("> > deep", BlockRef::Paragraph { line: 1 });
        assert_eq!(seeded, "deep");
        assert_eq!(committed, "> > deepx");
    }

    #[test]
    fn roundtrip_quoted_list_item() {
        use crate::markdown::rendered_session::BlockRef;

        let (seeded, committed) =
            seed_mutate_commit("> - item", BlockRef::ListItem { line: 1, item: 0 });
        assert_eq!(seeded, "item");
        assert_eq!(committed, "> - itemx");
    }

    #[test]
    fn roundtrip_plain_list_item_unchanged() {
        use crate::markdown::rendered_session::BlockRef;

        let (seeded, committed) =
            seed_mutate_commit("- item", BlockRef::ListItem { line: 1, item: 0 });
        assert_eq!(seeded, "item");
        assert_eq!(committed, "- itemx");
    }

    fn view(top: f32, height: f32) -> egui::Rect {
        egui::Rect::from_min_size(egui::pos2(0.0, top), egui::vec2(800.0, height))
    }

    #[test]
    fn arrow_nav_scroll_stays_put_when_target_visible() {
        // Short document that fits the view (the flicker case): never scroll.
        assert_eq!(
            arrow_nav_scroll_offset(400.0, 420.0, view(0.0, 900.0), 700.0),
            None
        );
        // Long document, target on screen.
        assert_eq!(
            arrow_nav_scroll_offset(1200.0, 1220.0, view(1000.0, 600.0), 5000.0),
            None
        );
        // Tall block (long list) that covers the whole view: still visible, stay.
        assert_eq!(
            arrow_nav_scroll_offset(500.0, 3000.0, view(1000.0, 600.0), 5000.0),
            None
        );
    }

    #[test]
    fn arrow_nav_reveal_is_scoped_by_epoch_and_cancelled_by_explicit_scrolls() {
        let ctx = egui::Context::default();
        let nav = egui::Id::new("reveal_scope_nav");
        let reveal: ArrowNavReveal = (egui::Id::new("target"), 0, true);
        let _ = ctx.run_ui(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show_inside(ctx, |ui| {
                ui.memory_mut(|m| m.data.insert_temp(arrow_nav_reveal_key(nav, 1), reveal));
                assert_ne!(arrow_nav_reveal_key(nav, 1), arrow_nav_reveal_key(nav, 2));

                // Another epoch's cancel leaves it; this epoch's (Ctrl+Home/End,
                // nav buttons, wheel) removes it.
                cancel_arrow_nav_reveal(ui, nav, 2);
                assert!(ui
                    .memory(|m| m
                        .data
                        .get_temp::<ArrowNavReveal>(arrow_nav_reveal_key(nav, 1)))
                    .is_some());
                cancel_arrow_nav_reveal(ui, nav, 1);
                assert!(ui
                    .memory(|m| m
                        .data
                        .get_temp::<ArrowNavReveal>(arrow_nav_reveal_key(nav, 1)))
                    .is_none());
            });
        });
    }

    #[test]
    fn nav_button_click_cancels_the_arrow_reveal_before_it_scrolls() {
        // Through `MarkdownEditor`: an arrow-move reveal is pending for a widget far
        // below the view, and the same pass clicks the Top button. The click must
        // drop the reveal before `apply_pending_arrow_navigation` scrolls to it, so
        // the view stays at the top on that pass and after it.
        let ctx = egui::Context::default();
        crate::fonts::setup_fonts_lazy(&ctx);
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let editor_id = egui::Id::new("nav_button_reveal_test");
        let nav = editor_id.with("nav_scroll_target");
        let target = egui::Id::new("nav_button_reveal_target");
        let mut content: String = (0..200).map(|i| format!("Paragraph {i}\n\n")).collect();

        let mut run_frame = |events: Vec<egui::Event>, reveal: bool| {
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show_inside(ctx, |ui| {
                        // The reveal's target: a widget far below the view.
                        let far = egui::Rect::from_min_size(
                            egui::pos2(10.0, 5000.0),
                            egui::vec2(100.0, 20.0),
                        );
                        let _ = ui.interact(far, target, egui::Sense::hover());
                        if reveal {
                            let pending: ArrowNavReveal = (target, 0, true);
                            ui.memory_mut(|m| {
                                m.data.insert_temp(arrow_nav_reveal_key(nav, 0), pending)
                            });
                        }
                        let _ = MarkdownEditor::new(&mut content)
                            .mode(EditorMode::Rendered)
                            .font_size(14.0)
                            .id(editor_id)
                            .show(ui);
                    });
                },
            );
            painted_galleys(&output)
        };
        let first_para_y = |painted: &[(egui::Pos2, String)]| {
            painted
                .iter()
                .find(|(_, text)| text == "Paragraph 0")
                .map(|(pos, _)| pos.y)
        };

        let mut painted = Vec::new();
        for _ in 0..3 {
            painted = run_frame(Vec::new(), false);
        }
        let top_y = first_para_y(&painted).expect("first paragraph painted at the top");

        // Hover the top-right corner so the buttons are drawn, then find Top.
        let near_buttons = egui::pos2(screen.max.x - 30.0, screen.min.y + 30.0);
        let mut top_button = None;
        for _ in 0..2 {
            painted = run_frame(vec![egui::Event::PointerMoved(near_buttons)], false);
            top_button = painted
                .iter()
                .find(|(_, text)| text == crate::ui::phosphor_icons::CARET_UP)
                .map(|(pos, _)| *pos + egui::vec2(3.0, 3.0));
        }
        let top_button = top_button.expect("Top nav button drawn");

        let button = |pressed| egui::Event::PointerButton {
            pos: top_button,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let click = vec![
            egui::Event::PointerMoved(top_button),
            button(true),
            button(false),
        ];
        assert_eq!(first_para_y(&run_frame(click, true)), Some(top_y));
        assert!(
            ctx.data(|d| d.get_temp::<ArrowNavReveal>(arrow_nav_reveal_key(nav, 0)))
                .is_none(),
            "the Top click must drop the pending reveal"
        );
        for _ in 0..10 {
            assert_eq!(
                first_para_y(&run_frame(Vec::new(), false)),
                Some(top_y),
                "the view must not move toward the dropped reveal's target"
            );
        }
    }

    #[test]
    fn arrow_nav_reveal_rect_is_the_caret_row() {
        // A paragraph taller than the viewport: reveal the row holding the caret,
        // not the whole editor (which already spans the viewport and would not scroll).
        let editor = egui::Rect::from_min_max(egui::pos2(0.0, 100.0), egui::pos2(500.0, 3000.0));
        let down = arrow_nav_reveal_rect(editor, true);
        assert_eq!(
            (down.top(), down.bottom()),
            (100.0, 100.0 + ARROW_NAV_MIN_VISIBLE_PX)
        );
        let up = arrow_nav_reveal_rect(editor, false);
        assert_eq!(
            (up.top(), up.bottom()),
            (3000.0 - ARROW_NAV_MIN_VISIBLE_PX, 3000.0)
        );
        // A one-row editor is revealed whole.
        let small = egui::Rect::from_min_max(egui::pos2(0.0, 10.0), egui::pos2(500.0, 20.0));
        assert_eq!(arrow_nav_reveal_rect(small, true), small);
        assert_eq!(arrow_nav_reveal_rect(small, false), small);
    }

    #[test]
    fn arrow_nav_scroll_brings_offscreen_target_into_range() {
        // Below the view: its top goes near the top of the view.
        assert_eq!(
            arrow_nav_scroll_offset(2000.0, 2020.0, view(1000.0, 600.0), 5000.0),
            Some(1992.0)
        );
        // Above the view.
        assert_eq!(
            arrow_nav_scroll_offset(100.0, 120.0, view(1000.0, 600.0), 5000.0),
            Some(92.0)
        );
        // Near the end: clamped to the max offset, never past the content.
        assert_eq!(
            arrow_nav_scroll_offset(4900.0, 4920.0, view(1000.0, 600.0), 5000.0),
            Some(4400.0)
        );
        // Barely peeking in at the bottom edge counts as not visible.
        assert_eq!(
            arrow_nav_scroll_offset(1595.0, 1615.0, view(1000.0, 600.0), 5000.0),
            Some(1587.0)
        );
    }

    #[test]
    fn roundtrip_blank_list_item_keeps_marker() {
        use crate::markdown::rendered_session::BlockRef;

        // `- ` with no content: typing into it must write after the marker.
        let (_seeded, committed) = seed_mutate_commit(
            "- a\n\n- \n\n- b\n",
            BlockRef::ListItem { line: 3, item: 1 },
        );
        assert_eq!(committed, "- a\n\n- x\n\n- b\n");
    }

    #[test]
    fn roundtrip_blank_list_item_keeps_nested_list() {
        use crate::markdown::rendered_session::BlockRef;

        // Only the marker line is edited; the nested list below it is untouched.
        let (_seeded, committed) =
            seed_mutate_commit("- \n  - child\n", BlockRef::ListItem { line: 1, item: 0 });
        assert_eq!(committed, "- x\n  - child\n");
    }

    #[test]
    fn roundtrip_bare_marker_list_item_keeps_marker() {
        use crate::markdown::rendered_session::BlockRef;

        // `-` / `1.` with nothing after (no trailing space) is an empty item too.
        for (src, block, want) in [
            (
                "-\n- next\n",
                BlockRef::ListItem { line: 1, item: 0 },
                "- x\n- next\n",
            ),
            ("*\n", BlockRef::ListItem { line: 1, item: 0 }, "* x\n"),
            (
                "1.\n2. b\n",
                BlockRef::ListItem { line: 1, item: 0 },
                "1. x\n2. b\n",
            ),
            ("  -\n", BlockRef::ListItem { line: 1, item: 0 }, "  - x\n"),
            // A tab after the marker is a separator and is kept.
            (
                "-\t\n- next\n",
                BlockRef::ListItem { line: 1, item: 0 },
                "-\tx\n- next\n",
            ),
            ("1.\t\n", BlockRef::ListItem { line: 1, item: 0 }, "1.\tx\n"),
        ] {
            let (seeded, committed) = seed_mutate_commit(src, block);
            assert_eq!(seeded, "", "seed for {src:?}");
            assert_eq!(committed, want, "commit for {src:?}");
        }
    }

    #[test]
    fn bare_marker_text_outside_a_list_item_is_content() {
        // Only a list item's marker line has a bare-marker prefix; elsewhere `1.`
        // or `-` is text and must load and commit as such.
        for text in ["1.", "2)", "-", "+"] {
            assert_eq!(split_container_prefix(text), ("", text));
            assert_eq!(split_list_item_prefix(text), (text, ""));
            assert_eq!(extract_paragraph_content(text, 1, 1), text);
            assert_eq!(extract_list_item_content(text, 1, 1), "");

            let mut source = format!("{text}\n");
            update_source_range(&mut source, 1, 1, &format!("{text}x"));
            assert_eq!(source, format!("{text}x\n"), "paragraph {text:?}");

            let mut source = format!("{text}\n");
            update_list_item_source_range(&mut source, 1, 1, "x");
            assert_eq!(source, format!("{text} x\n"), "list item {text:?}");
        }
        // Quoted and indented lines too.
        assert_eq!(split_container_prefix("> 1."), ("> ", "1."));
        assert_eq!(split_list_item_prefix("> 1."), ("> 1.", ""));
        assert_eq!(
            extract_paragraph_content("- a\n\n  1.\n", 3, 3),
            "1.",
            "indented paragraph row"
        );
    }

    #[test]
    fn culled_blank_item_commit_keeps_its_nested_list() {
        use crate::markdown::rendered_session::{BlockEditState, BlockRef};

        // The item was not drawn this frame, so no edit node is registered and the
        // commit resolves its span from the AST: the item node spans the nested
        // list, which must stay below the marker line.
        for src in ["- \n  - child\n", "-\n  - child\n"] {
            let ctx = egui::Context::default();
            let block = BlockRef::ListItem { line: 1, item: 0 };
            let mut source = src.to_string();
            let mut edit_state = EditState::new();
            let mut state = BlockEditState {
                text: "x".to_string(),
                dirty: true,
                ..Default::default()
            };
            write_session_block_to_source(&ctx, block, &mut state, &mut source, &mut edit_state);
            assert_eq!(source, "- x\n  - child\n", "commit for {src:?}");
        }
    }

    /// A task item hard-wrapped over several source lines with a hanging indent
    /// (the shape of `docs/technical/platform/v0.3.1-quick-manual-test.md`).
    const WRAPPED_TASK_LIST: &str = "- [ ] **B1. Reload.** Open a saved `.md`, back in\n  Ferrite **Ctrl+Shift+R** → content updates.\n  Loads the disk version.\n\n- [ ] **B2. Search.** Save a file in your\n  workspace.\n\n- [ ] B3 has no inline markup and\n  wraps onto a second line.\n";

    #[test]
    fn seed_session_block_text_list_item_includes_continuation_lines() {
        use crate::markdown::rendered_session::{BlockRef, RenderedEditSession};

        // Rendered view showed only the first source line of a wrapped list
        // item ("…back in") because the seed read a single line.
        let block = BlockRef::FormattedListItem {
            line: 1,
            item: 0,
            structural: false,
        };
        let mut session = RenderedEditSession::new();
        seed_session_block_text(&mut session, block, WRAPPED_TASK_LIST, &EditState::new());

        let state = session.blocks.get(&block).expect("block seeded");
        assert_eq!(
            state.text,
            "**B1. Reload.** Open a saved `.md`, back in\nFerrite **Ctrl+Shift+R** → content updates.\nLoads the disk version."
        );
        assert!(!state.dirty);
    }

    #[test]
    fn roundtrip_wrapped_list_item_keeps_continuation_lines() {
        use crate::markdown::rendered_session::BlockRef;

        // Committing an edit used to replace the item's whole source span with
        // its first line, deleting the continuation lines from the file.
        let block = BlockRef::FormattedListItem {
            line: 1,
            item: 0,
            structural: false,
        };
        let (_, committed) = seed_mutate_commit(WRAPPED_TASK_LIST, block);
        assert_eq!(
            committed,
            WRAPPED_TASK_LIST.replace("disk version.", "disk version.x")
        );
    }

    /// Text and position of every galley painted in a frame.
    fn painted_galleys(output: &egui::FullOutput) -> Vec<(egui::Pos2, String)> {
        fn walk(shape: &egui::Shape, out: &mut Vec<(egui::Pos2, String)>) {
            match shape {
                egui::Shape::Text(text) => out.push((text.pos, text.galley.text().to_string())),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for clipped in &output.shapes {
            walk(&clipped.shape, &mut out);
        }
        out
    }

    #[test]
    fn wrapped_task_item_renders_every_line_and_survives_an_edit() {
        // End to end through `MarkdownEditor` in Rendered mode: every source line
        // of a hard-wrapped task item is painted, and click → type → Enter keeps
        // all of them in the file. Shift+Enter must not add a line either. Covers
        // an item with inline markup (B1) and a plain-text one (B3).
        for item_text in ["Loads the disk version.", "wraps onto a second line."] {
            for enter_modifiers in [egui::Modifiers::NONE, egui::Modifiers::SHIFT] {
                wrapped_task_item_edit_roundtrip(item_text, enter_modifiers);
            }
        }
    }

    fn wrapped_task_item_edit_roundtrip(item_text: &str, enter_modifiers: egui::Modifiers) {
        let ctx = egui::Context::default();
        crate::fonts::setup_fonts_lazy(&ctx);
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let mut content = WRAPPED_TASK_LIST.to_string();

        let run_frame = |content: &mut String, events: Vec<egui::Event>| {
            let mut changed = false;
            // Modifiers are held for the frame that carries the key press.
            let modifiers = if events.iter().any(|e| matches!(e, egui::Event::Key { .. })) {
                enter_modifiers
            } else {
                egui::Modifiers::NONE
            };
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    modifiers,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show_inside(ctx, |ui| {
                        changed = MarkdownEditor::new(content)
                            .mode(EditorMode::Rendered)
                            .font_size(14.0)
                            .id(egui::Id::new("wrapped_task_item_test"))
                            .show(ui)
                            .changed;
                    });
                },
            );
            (painted_galleys(&output), changed)
        };

        let mut painted = Vec::new();
        for _ in 0..4 {
            let (galleys, changed) = run_frame(&mut content, Vec::new());
            assert!(
                !changed,
                "viewing a wrapped list item must not edit the source"
            );
            painted = galleys;
        }
        assert_eq!(content, WRAPPED_TASK_LIST);
        let all_text: String = painted.iter().map(|(_, text)| text.as_str()).collect();
        for expected in [
            "back in",
            "content updates.",
            "Loads the disk version.",
            "Save a file in your",
            "workspace.",
            "B3 has no inline markup and",
            "wraps onto a second line.",
        ] {
            assert!(
                all_text.contains(expected),
                "rendered view is missing {expected:?}; painted: {all_text:?}"
            );
        }

        // Click into the item, type a character, press Enter, then click another item.
        let galley_pos = |needle: &str| {
            painted
                .iter()
                .find(|(_, text)| text.contains(needle))
                .map(|(pos, _)| *pos + egui::vec2(20.0, 5.0))
                .expect("item galley")
        };
        let click = |pos: egui::Pos2| {
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            vec![egui::Event::PointerMoved(pos), button(true), button(false)]
        };
        run_frame(&mut content, click(galley_pos(item_text)));
        run_frame(&mut content, Vec::new());
        run_frame(&mut content, Vec::new());
        run_frame(&mut content, vec![egui::Event::Text("Z".to_string())]);
        run_frame(
            &mut content,
            vec![egui::Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: enter_modifiers,
            }],
        );
        run_frame(&mut content, Vec::new());
        run_frame(&mut content, click(galley_pos("workspace.")));
        run_frame(&mut content, Vec::new());

        assert!(
            content.contains('Z'),
            "typed text did not reach the source ({item_text:?}, {enter_modifiers:?}): {content:?}"
        );
        assert_eq!(
            content.replace('Z', ""),
            WRAPPED_TASK_LIST,
            "the edit must keep every line of the item and add no line break \
             ({item_text:?}, {enter_modifiers:?})"
        );
    }

    /// Rendered editor driven the way the app drives it: one `Tab`, the shared
    /// session id, and the end-of-frame live write-through.
    struct RenderedTabHarness {
        ctx: egui::Context,
        state: crate::state::AppState,
        painted: Vec<(egui::Pos2, String)>,
    }

    impl RenderedTabHarness {
        fn new(content: &str) -> Self {
            let ctx = egui::Context::default();
            crate::fonts::setup_fonts_lazy(&ctx);
            let mut state =
                crate::state::AppState::with_settings(crate::config::Settings::default());
            let tab = state.active_tab_mut().expect("tab");
            let _ = tab.install_text(content.to_string());
            tab.mark_saved();
            let mut harness = Self {
                ctx,
                state,
                painted: Vec::new(),
            };
            harness.idle(4);
            assert_eq!(
                harness.content(),
                content,
                "viewing must not edit the source"
            );
            harness
        }

        fn content(&self) -> String {
            self.state.active_tab().expect("tab").materialize_text()
        }

        fn active_block(&self) -> Option<rendered_session::BlockRef> {
            let tab = self.state.active_tab().expect("tab");
            rendered_session::load_ctx(&self.ctx, rendered_session::rendered_editor_id(tab.id))
                .active
        }

        fn frame(&mut self, events: Vec<egui::Event>, modifiers: egui::Modifiers) {
            let tab = self.state.active_tab_mut().expect("tab");
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
            let output = self.ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    modifiers,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show_inside(ctx, |ui| {
                        let source_epoch = tab.source_epoch();
                        let mut text = tab.materialize_text();
                        let output = MarkdownEditor::new(&mut text)
                            .mode(EditorMode::Rendered)
                            .font_size(14.0)
                            .source_epoch(source_epoch)
                            .id(rendered_session::rendered_editor_id(tab.id))
                            .show(ui);
                        let _ = tab.install_text(text);
                        finish_rendered_content_frame(
                            ui.ctx(),
                            tab,
                            output.changed,
                            output.undo_recorded,
                        );
                    });
                },
            );
            self.painted = painted_galleys(&output);
        }

        fn idle(&mut self, frames: usize) {
            for _ in 0..frames {
                self.frame(Vec::new(), egui::Modifiers::NONE);
            }
        }

        /// Click a little way into the painted text that contains `needle`.
        fn click_text(&mut self, needle: &str) {
            let pos = self
                .painted
                .iter()
                .find(|(_, text)| text.contains(needle))
                .map(|(pos, _)| *pos + egui::vec2(20.0, 5.0))
                .unwrap_or_else(|| panic!("no painted text contains {needle:?}"));
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(
                vec![egui::Event::PointerMoved(pos), button(true), button(false)],
                egui::Modifiers::NONE,
            );
            self.idle(2);
        }

        fn type_text(&mut self, text: &str) {
            self.frame(
                vec![egui::Event::Text(text.to_string())],
                egui::Modifiers::NONE,
            );
        }

        fn press(&mut self, key: Key, modifiers: egui::Modifiers) {
            self.frame(
                vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers,
                }],
                modifiers,
            );
        }
    }

    const FORMATTED_PARAGRAPHS: &str = "Some **bold** text here\n\nnext paragraph\n\nlast\n";
    const PLAIN_PARAGRAPHS: &str = "Some plain text here\n\nnext paragraph\n\nlast\n";

    #[test]
    fn paragraph_enter_commits_without_breaking_the_line() {
        // Plain Enter ends the edit: no line break lands in the paragraph and the
        // paragraphs after it are untouched.
        for doc in [FORMATTED_PARAGRAPHS, PLAIN_PARAGRAPHS] {
            let mut editor = RenderedTabHarness::new(doc);
            editor.click_text("Some");
            assert!(
                editor.active_block().is_some(),
                "click must start an edit ({doc:?})"
            );
            editor.type_text("Z");
            editor.press(Key::Enter, egui::Modifiers::NONE);
            editor.idle(3);

            assert!(
                editor.content().contains('Z'),
                "typed text lost: {:?}",
                editor.content()
            );
            assert_eq!(editor.content().replace('Z', ""), doc);
            assert_eq!(
                editor.active_block(),
                None,
                "Enter must leave the block ({doc:?})"
            );
        }
    }

    #[test]
    fn paragraph_soft_break_keeps_the_following_paragraphs() {
        // Shift+Enter adds a line to the paragraph. The blank line after it must
        // survive, or the next paragraph merges in and is then cut off.
        for doc in [FORMATTED_PARAGRAPHS, PLAIN_PARAGRAPHS] {
            let first_line = doc.lines().next().expect("first line");
            let rest = &doc[first_line.len()..];
            let assert_soft_break = |content: &str, when: &str| {
                let head = content.strip_suffix(rest).unwrap_or_else(|| {
                    panic!("{when}: following paragraphs changed ({doc:?}): {content:?}")
                });
                assert!(head.contains("\nQ"), "{when}: no soft break in {content:?}");
                assert_eq!(head.replace("\nQ", ""), first_line, "{when}: {content:?}");
            };

            let mut editor = RenderedTabHarness::new(doc);
            editor.click_text("Some");
            editor.press(Key::Enter, egui::Modifiers::SHIFT);
            editor.type_text("Q");
            editor.idle(3);
            assert_soft_break(&editor.content(), "while editing");

            editor.click_text("last");
            editor.idle(3);
            assert_soft_break(&editor.content(), "after leaving the block");
        }
    }

    #[test]
    fn soft_breaks_do_not_swap_the_text_of_blocks_below() {
        // Two soft breaks push every later block down two lines, onto lines whose
        // buffers were seeded from another block. Each block must still show, and
        // edit, its own text.
        let doc = "Top **t** one\n\n# First\n\n# Second\n\nB **b** two\n\nC **c** three\n\nD **d** four\n";
        let mut editor = RenderedTabHarness::new(doc);
        editor.click_text("one");
        for _ in 0..2 {
            editor.press(Key::Enter, egui::Modifiers::SHIFT);
            editor.type_text("Q");
        }
        editor.idle(3);

        let rest = doc.strip_prefix("Top **t** one").expect("first line");
        assert!(editor.content().ends_with(rest), "{:?}", editor.content());
        let painted_count = |editor: &RenderedTabHarness, text: &str| {
            editor.painted.iter().filter(|(_, t)| t == text).count()
        };
        for text in ["First", "Second", "B b two", "C c three", "D d four"] {
            assert_eq!(
                painted_count(&editor, text),
                1,
                "{text:?} must be painted once: {:?}",
                editor.painted
            );
        }

        // Editing a shifted block changes that block only.
        editor.click_text("three");
        editor.type_text("Z");
        editor.press(Key::Enter, egui::Modifiers::NONE);
        editor.idle(3);
        assert!(editor.content().contains('Z'), "{:?}", editor.content());
        assert!(
            editor.content().replace('Z', "").ends_with(rest),
            "{:?}",
            editor.content()
        );
    }

    /// A list item holding more than one paragraph: a second (formatted) paragraph,
    /// a code block, a quote, a nested list, and a paragraph after the nested list.
    const LIST_ITEM_WITH_BLOCKS: &str = "- first para of item\n\n  SECONDPARA of **item**\n\n  ```\n  CODEINITEM\n  ```\n\n  > QUOTEINITEM\n\n  - nested entry\n\n  AFTERNESTED tail\n- next item\n\nTRAILING paragraph\n";

    #[test]
    fn list_item_shows_all_of_its_blocks_in_source_order() {
        let editor = RenderedTabHarness::new(LIST_ITEM_WITH_BLOCKS);
        let mut previous_y = f32::NEG_INFINITY;
        for needle in [
            "first para of item",
            "SECONDPARA",
            "CODEINITEM",
            "QUOTEINITEM",
            "nested entry",
            "AFTERNESTED",
            "next item",
            "TRAILING",
        ] {
            let matches: Vec<f32> = editor
                .painted
                .iter()
                .filter(|(_, text)| text.contains(needle))
                .map(|(pos, _)| pos.y)
                .collect();
            assert_eq!(
                matches.len(),
                1,
                "{needle:?} must be painted exactly once: {:?}",
                editor.painted
            );
            assert!(
                matches[0] > previous_y,
                "{needle:?} is painted out of source order: {:?}",
                editor.painted
            );
            previous_y = matches[0];
        }
    }

    #[test]
    fn list_item_child_paragraphs_edit_in_place() {
        // The formatted paragraph before the nested list and the plain one after it.
        for needle in ["SECONDPARA", "AFTERNESTED"] {
            let mut editor = RenderedTabHarness::new(LIST_ITEM_WITH_BLOCKS);
            editor.click_text(needle);
            editor.type_text("Z");
            editor.press(Key::Enter, egui::Modifiers::NONE);
            editor.idle(3);

            let content = editor.content();
            let line_with_edit = content
                .lines()
                .find(|line| line.contains('Z'))
                .unwrap_or_else(|| panic!("typed text lost ({needle}): {content:?}"))
                .to_string();
            // The click puts the caret inside the word, so the typed letter may split it.
            assert!(
                line_with_edit.replace('Z', "").contains(needle),
                "edit landed in {line_with_edit:?}"
            );
            assert_eq!(editor.content().replace('Z', ""), LIST_ITEM_WITH_BLOCKS);
        }
    }

    #[test]
    fn indentation_is_container_prefix_not_editable_text() {
        // (source, text to click, expected edit buffer). The indent that keeps a block
        // inside its list item is not part of the buffer, and an edit puts back every
        // line's own indent / quote markers: only the typed letter changes the source.
        for (source, needle, buffer) in [
            (
                LIST_ITEM_WITH_BLOCKS,
                "SECONDPARA",
                "SECONDPARA of **item**",
            ),
            (LIST_ITEM_WITH_BLOCKS, "AFTERNESTED", "AFTERNESTED tail"),
            (LIST_ITEM_WITH_BLOCKS, "QUOTEINITEM", "QUOTEINITEM"),
            (
                "- item\n\n  ## HEADINITEM\n\n  tail\n",
                "HEADINITEM",
                "HEADINITEM",
            ),
            (
                "- item\n\n  WRAPONE one\n  wrap two\n\nend\n",
                "WRAPONE",
                "WRAPONE one\nwrap two",
            ),
            (
                "TOPLEVEL one\n   indented cont\n\nend\n",
                "TOPLEVEL",
                "TOPLEVEL one\nindented cont",
            ),
            (
                "> QUOTED one\nlazy cont\n\nend\n",
                "QUOTED",
                "QUOTED one\nlazy cont",
            ),
            ("  LEADING spaces\n\nend\n", "LEADING", "LEADING spaces"),
            // A continuation line may start with what looks like a list marker.
            (
                "NUMBERED text\n2. is not a list\n\nend\n",
                "NUMBERED",
                "NUMBERED text\n2. is not a list",
            ),
        ] {
            let mut editor = RenderedTabHarness::new(source);
            editor.click_text(needle);
            editor.idle(2);
            let tab_id = editor.state.active_tab().expect("tab").id;
            let session = rendered_session::load_ctx(
                &editor.ctx,
                rendered_session::rendered_editor_id(tab_id),
            );
            let active = session
                .active
                .unwrap_or_else(|| panic!("{needle}: no active block"));
            assert_eq!(
                session.blocks[&active].text, buffer,
                "{needle}: edit buffer"
            );

            editor.type_text("Z");
            editor.press(Key::Enter, egui::Modifiers::NONE);
            editor.idle(3);
            assert!(editor.content().contains('Z'), "{needle}: typed text lost");
            assert_eq!(editor.content().replace('Z', ""), source, "{needle}");
        }
    }

    #[test]
    fn list_item_table_renders_and_edits_inside_the_item() {
        let mut editor = RenderedTabHarness::new(
            "1. item\n\n   | HEADCELL | b |\n   |---|---|\n   | BODYCELL | 2 |\n\nAFTER\n",
        );
        editor.idle(2);
        for needle in ["HEADCELL", "BODYCELL"] {
            assert!(
                editor.painted.iter().any(|(_, text)| text.contains(needle)),
                "{needle} not painted: {:?}",
                editor.painted
            );
        }

        editor.click_text("BODYCELL");
        editor.type_text("Z");
        editor.idle(2);
        editor.click_text("AFTER");
        editor.idle(3);

        let content = editor.content();
        let table_lines: Vec<&str> = content.lines().filter(|l| l.contains('|')).collect();
        assert_eq!(table_lines.len(), 3, "{content:?}");
        assert!(table_lines.iter().any(|l| l.contains('Z')), "{content:?}");
        assert!(
            table_lines.iter().all(|l| l.starts_with("   |")),
            "table left its list item: {content:?}"
        );
    }

    #[test]
    fn nested_code_block_and_table_writes_keep_their_container_prefix() {
        // A block inside a list item or a quote is indented / quoted on every line;
        // writing it back bare would move it out of its container.
        let mut source = "- item\n\n  ```rs\n  old();\n  ```\n\n  tail\n".to_string();
        update_code_block(&mut source, 3, 5, "rs", "new();\n\nmore();");
        assert_eq!(
            source,
            "- item\n\n  ```rs\n  new();\n\n  more();\n  ```\n\n  tail\n"
        );

        let mut source = "> ```\n> old\n> ```\n".to_string();
        update_code_block(&mut source, 1, 3, "", "new\n\nmore");
        assert_eq!(source, "> ```\n> new\n>\n> more\n> ```\n");

        let mut source = "1. item\n\n   | a |\n   |---|\n   | 1 |\n\nafter\n".to_string();
        update_table_in_source(&mut source, 3, 5, "| a |\n|---|\n| 2 |\n| 3 |");
        assert_eq!(
            source,
            "1. item\n\n   | a |\n   |---|\n   | 2 |\n   | 3 |\n\nafter\n"
        );

        // Top-level blocks are written as before.
        let mut source = "```rs\nold();\n```\n".to_string();
        update_code_block(&mut source, 1, 3, "rs", "new();");
        assert_eq!(source, "```rs\nnew();\n```\n");
    }

    /// Set the active block's buffer as an edit would, then run the end-of-frame
    /// write-through `frames` times.
    fn live_write_frames(
        ctx: &egui::Context,
        tab: &mut crate::state::Tab,
        block: rendered_session::BlockRef,
        text: &str,
        frames: usize,
    ) {
        let editor_id = rendered_session::rendered_editor_id(tab.id);
        let mut session = rendered_session::load_for_epoch_ctx(ctx, editor_id, tab.source_epoch());
        session.on_text_changed(block, text.to_string());
        session.active = Some(block);
        rendered_session::save_for_epoch_ctx(ctx, editor_id, tab.source_epoch(), session);
        for _ in 0..frames {
            finish_rendered_content_frame(ctx, tab, false, false);
        }
    }

    #[test]
    fn live_write_through_replaces_only_the_lines_it_wrote() {
        use crate::markdown::rendered_session::BlockRef;

        let ctx = egui::Context::default();
        let mut state = crate::state::AppState::with_settings(crate::config::Settings::default());
        let tab = state.active_tab_mut().expect("tab");
        let block = BlockRef::Paragraph { line: 3 };
        let mut edit = |tab: &mut crate::state::Tab, text: &str| {
            live_write_frames(&ctx, tab, block, text, 3);
            tab.materialize_text()
        };

        let _ = tab.install_text("before\n\npara\n\nnext\n".to_string());
        // Growing inserts lines; shrinking removes only the paragraph's own lines.
        assert_eq!(edit(tab, "pa\nra"), "before\n\npa\nra\n\nnext\n");
        assert_eq!(edit(tab, "pa\nra\nx"), "before\n\npa\nra\nx\n\nnext\n");
        assert_eq!(edit(tab, "para"), "before\n\npara\n\nnext\n");
        // An empty row splits the paragraph in the source; the buffer still owns all
        // three lines, so later frames neither duplicate nor orphan the last one.
        assert_eq!(edit(tab, "a\n\nb"), "before\n\na\n\nb\n\nnext\n");
        assert_eq!(edit(tab, "a\n\nbc"), "before\n\na\n\nbc\n\nnext\n");
        // Same for a row that starts another kind of block.
        assert_eq!(edit(tab, "a\n# h"), "before\n\na\n# h\n\nnext\n");
        assert_eq!(edit(tab, "a"), "before\n\na\n\nnext\n");
        // Emptied, then typed into again: the blank separator lines stay.
        assert_eq!(edit(tab, ""), "before\n\n\nnext\n");
        assert_eq!(edit(tab, "z"), "before\n\nz\n\nnext\n");
    }

    #[test]
    fn wrapped_list_item_commit_shrinks_and_drops_emptied_rows() {
        use crate::markdown::rendered_session::BlockRef;

        let block = BlockRef::ListItem { line: 1, item: 0 };
        let commit = |source: &str, text: &str| {
            let ctx = egui::Context::default();
            let mut source = source.to_string();
            let mut state = rendered_session::BlockEditState {
                text: text.to_string(),
                dirty: true,
                ..Default::default()
            };
            write_session_block_to_source(
                &ctx,
                block,
                &mut state,
                &mut source,
                &mut EditState::new(),
            );
            source
        };
        let source = "- one\n    two\n  three\n- next\n";

        // Rows joined in the buffer: the item's surplus source line goes, the next item stays.
        assert_eq!(
            commit(source, "one two\nthree"),
            "- one two\n    three\n- next\n"
        );
        // A row emptied by the edit must not leave a blank line that splits the item.
        assert_eq!(commit(source, "one\n\nthree"), "- one\n    three\n- next\n");
        // Unchanged text writes the item back byte for byte, uneven indents included.
        assert_eq!(commit(source, "one\ntwo\nthree"), source);
        // Everything deleted: the marker line remains, as for a single-line item.
        assert_eq!(commit(source, ""), "- \n- next\n");
    }

    #[test]
    fn strip_inserted_newlines_keeps_seeded_line_breaks() {
        // Enter (or a pasted line break) inside a wrapped item is dropped…
        assert_eq!(
            strip_inserted_newlines("one\ntwo", "one\ntw\no".to_string()),
            "one\ntwo"
        );
        assert_eq!(
            strip_inserted_newlines("one\ntwo", "one\nPASTE\nDtwo".to_string()),
            "one\nPASTEDtwo"
        );
        // …also when it replaces a selection spanning the existing break.
        assert_eq!(
            strip_inserted_newlines("one\ntwo", "onx\nyo".to_string()),
            "onxyo"
        );
        // Edits that add no newline pass through, including deleting the break.
        assert_eq!(
            strip_inserted_newlines("one\ntwo", "one\ntwo!".to_string()),
            "one\ntwo!"
        );
        assert_eq!(
            strip_inserted_newlines("one\ntwo", "onetwo".to_string()),
            "onetwo"
        );
        // Multi-byte neighbours must not split a char boundary.
        assert_eq!(strip_inserted_newlines("é→ü", "é→\nü".to_string()), "é→ü");
        assert_eq!(
            strip_inserted_newlines("中文", "中\n文".to_string()),
            "中文"
        );
        // `é`/`ü` share a lead byte and `é`/`©` a trail byte: the byte-wise common
        // prefix / suffix ends inside a char and has to back off to a boundary.
        assert_eq!(strip_inserted_newlines("é", "ü\né".to_string()), "üé");
        assert_eq!(strip_inserted_newlines("é", "x\n©".to_string()), "x©");
    }

    #[test]
    fn rendered_caret_source_position_wrapped_list_item_adds_hanging_indent() {
        use crate::markdown::rendered_session::BlockRef;

        let source = "- [ ] first row\n  second row";
        let block = BlockRef::ListItem { line: 1, item: 0 };
        let text = "first row\nsecond row";
        // First row: after the `- [ ] ` marker.
        assert_eq!(
            rendered_caret_source_position(source, block, text, 2),
            Some((0, 8))
        );
        // Second row, three chars in: after the two-space hanging indent.
        assert_eq!(
            rendered_caret_source_position(source, block, text, 13),
            Some((1, 5))
        );
    }

    #[test]
    fn roundtrip_wrapped_plain_list_item_keeps_continuation_lines() {
        use crate::markdown::rendered_session::BlockRef;

        let source = "intro\n\n1. first line\n   second line\n2. other";
        let (seeded, committed) =
            seed_mutate_commit(source, BlockRef::ListItem { line: 3, item: 0 });
        assert_eq!(seeded, "first line\nsecond line");
        // The ordered item's own three-space hanging indent is kept.
        assert_eq!(
            committed,
            "intro\n\n1. first line\n   second linex\n2. other"
        );
    }

    #[test]
    fn roundtrip_wrapped_list_item_leaves_nested_list_alone() {
        use crate::markdown::rendered_session::BlockRef;

        let source = "- parent line\n  wrapped\n  - child one\n  - child two\n";
        let (seeded, committed) =
            seed_mutate_commit(source, BlockRef::ListItem { line: 1, item: 0 });
        assert_eq!(seeded, "parent line\nwrapped");
        assert_eq!(
            committed,
            "- parent line\n  wrappedx\n  - child one\n  - child two\n"
        );
    }

    #[test]
    fn roundtrip_wrapped_quoted_list_item_keeps_quote_markers() {
        use crate::markdown::rendered_session::BlockRef;

        let source = "> - quoted item\n>   wrapped\n";
        let (seeded, committed) =
            seed_mutate_commit(source, BlockRef::ListItem { line: 1, item: 0 });
        assert_eq!(seeded, "quoted item\nwrapped");
        assert_eq!(committed, "> - quoted item\n>   wrappedx\n");
    }

    #[test]
    fn roundtrip_wrapped_list_item_preserves_crlf() {
        use crate::markdown::rendered_session::BlockRef;

        let source = "- one\r\n  two\r\n- next\r\n";
        let (seeded, committed) =
            seed_mutate_commit(source, BlockRef::ListItem { line: 1, item: 0 });
        assert_eq!(seeded, "one\ntwo");
        assert_eq!(committed, "- one\r\n  twox\r\n- next\r\n");
    }

    #[test]
    fn roundtrip_plain_paragraph_unchanged() {
        use crate::markdown::rendered_session::BlockRef;

        let (seeded, committed) = seed_mutate_commit("plain para", BlockRef::Paragraph { line: 1 });
        assert_eq!(seeded, "plain para");
        assert_eq!(committed, "plain parax");
    }

    #[test]
    fn write_session_block_culled_paragraph_uses_ast_end_line() {
        use crate::markdown::cache;
        use crate::markdown::rendered_session::BlockRef;

        let mut lines = Vec::with_capacity(400);
        for i in 1..=400 {
            if i == 199 || i == 203 {
                lines.push(String::new());
            } else if (200..=202).contains(&i) {
                lines.push(format!("para line {}", i - 199));
            } else {
                lines.push(format!("filler {i}"));
            }
        }
        let mut source = lines.join("\n");

        let doc = cache::get_or_parse(&source).expect("parse");
        let node = find_block_node_for_ref(&doc.root, BlockRef::Paragraph { line: 200 }, 200)
            .expect("paragraph at line 200");
        assert_eq!((node.start_line, node.end_line), (200, 202));

        let ctx = egui::Context::default();
        let mut edit_state = EditState::new();
        let mut state = rendered_session::BlockEditState {
            text: "para line 1".to_string(),
            dirty: true,
            ..Default::default()
        };
        write_session_block_to_source(
            &ctx,
            BlockRef::Paragraph { line: 200 },
            &mut state,
            &mut source,
            &mut edit_state,
        );

        let out = LineEnding::split_lines(&source);
        assert_eq!(out.len(), 398);
        assert_eq!(out[199], "para line 1");
        assert_eq!(out[200], "");
        assert_eq!(out[201], "filler 204");
        assert!(!source.contains("para line 2"));
        assert!(!source.contains("para line 3"));
    }

    fn collect_ast_inline_spans(node: &MarkdownNode) -> Vec<(String, bool)> {
        let mut spans = Vec::new();
        fn walk(node: &MarkdownNode, spans: &mut Vec<(String, bool)>) {
            match &node.node_type {
                MarkdownNodeType::Text(text) => spans.push((text.clone(), false)),
                MarkdownNodeType::Link { .. } => {
                    spans.push((node.text_content(), true));
                }
                _ => {
                    for child in &node.children {
                        walk(child, spans);
                    }
                }
            }
        }
        walk(node, &mut spans);
        spans
    }

    #[test]
    fn autolink_ast_spans_are_links_like_inline_markdown() {
        use crate::markdown::parser::parse_markdown;

        let bare = parse_markdown("https://example.com\n").unwrap();
        let bare_spans = collect_ast_inline_spans(&bare.root.children[0]);
        let bare_links: Vec<_> = bare_spans.iter().filter(|(_, is_link)| *is_link).collect();
        assert_eq!(bare_links.len(), 1);
        assert!(bare_links[0].0.contains("example.com"));

        let md = parse_markdown("[t](https://example.com)\n").unwrap();
        let md_spans = collect_ast_inline_spans(&md.root.children[0]);
        assert_eq!(md_spans.len(), 1);
        assert!(md_spans[0].1);
        assert_eq!(md_spans[0].0, "t");
    }

    fn paragraph_with_image_needs_ast_inline_widgets() {
        use crate::markdown::parser::parse_markdown;

        let doc = parse_markdown("![](assets/photo.png)\n").expect("parse");
        let para = doc
            .root
            .children
            .iter()
            .find(|n| matches!(n.node_type, MarkdownNodeType::Paragraph))
            .expect("paragraph");
        assert!(
            paragraph_needs_ast_inline_widgets(para),
            "image paragraphs must use AST widgets (render_image), not LayoutJob"
        );
        assert!(paragraph_has_image_for_test(para));
    }

    #[test]
    fn paragraph_with_bold_only_does_not_need_ast_widgets() {
        use crate::markdown::parser::parse_markdown;

        let doc = parse_markdown("**bold only**\n").expect("parse");
        let para = doc
            .root
            .children
            .iter()
            .find(|n| matches!(n.node_type, MarkdownNodeType::Paragraph))
            .expect("paragraph");
        assert!(!paragraph_needs_ast_inline_widgets(para));
    }

    #[test]
    fn failed_image_cache_skips_loader_within_backoff() {
        let now = Instant::now();
        let fail = ImageLoadResult::Failed {
            msg: "missing".to_string(),
            mtime: None,
            at: now,
        };
        let mut loads = 0u32;
        let result = load_image_with_fail_cache(Some(&fail), None, now, || {
            loads += 1;
            Err::<(), _>("should not load".to_string())
        });
        assert_eq!(loads, 0, "must not re-read a missing file within backoff");
        match result {
            Err(ImageLoadResult::Failed { msg, .. }) => assert_eq!(msg, "missing"),
            _ => panic!("expected cached failure"),
        }
    }

    #[test]
    fn failed_image_cache_retries_after_mtime_change() {
        let now = Instant::now();
        let old_mtime = SystemTime::UNIX_EPOCH;
        let new_mtime = SystemTime::UNIX_EPOCH + Duration::from_secs(10);
        let fail = ImageLoadResult::Failed {
            msg: "missing".to_string(),
            mtime: Some(old_mtime),
            at: now,
        };
        let mut loads = 0u32;
        let result = load_image_with_fail_cache(Some(&fail), Some(new_mtime), now, || {
            loads += 1;
            Ok("reloaded")
        });
        assert_eq!(loads, 1, "mtime change must retry even inside backoff");
        assert!(matches!(result, Ok("reloaded")));
    }

    #[test]
    fn failed_image_cache_retries_after_backoff() {
        let now = Instant::now();
        let fail = ImageLoadResult::Failed {
            msg: "missing".to_string(),
            mtime: None,
            at: now,
        };
        let later = now + IMAGE_FAIL_BACKOFF;
        let mut loads = 0u32;
        let result = load_image_with_fail_cache(Some(&fail), None, later, || {
            loads += 1;
            Err::<(), _>("still missing".to_string())
        });
        assert_eq!(loads, 1);
        match result {
            Err(ImageLoadResult::Failed { msg, .. }) => assert_eq!(msg, "still missing"),
            _ => panic!("expected fresh failure"),
        }
    }

    #[test]
    fn image_metadata_throttle_is_500ms() {
        let now = Instant::now();
        assert!(!should_refresh_image_metadata(now, now));
        assert!(!should_refresh_image_metadata(
            now,
            now + Duration::from_millis(499)
        ));
        assert!(should_refresh_image_metadata(
            now,
            now + Duration::from_millis(500)
        ));
    }
}
