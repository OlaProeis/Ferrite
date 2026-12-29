//! Document outline / Table of Contents module
//!
//! This module provides heading extraction and outline generation for markdown documents
//! and structured data files (JSON, YAML, TOML). It supports both raw markdown text parsing
//! (regex-based) and structured data parsing for tree-like outlines.

use crate::markdown::get_structured_file_type;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;

// ─────────────────────────────────────────────────────────────────────────────
// ContentType
// ─────────────────────────────────────────────────────────────────────────────

/// The type of content represented by an outline item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentType {
    /// A markdown heading with level 1-6
    Heading(u8),
    /// A generic fenced code block (```)
    CodeBlock,
    /// A Mermaid diagram block (```mermaid)
    MermaidDiagram,
    /// A markdown table (lines with | separators)
    Table,
    /// An image (![alt](url))
    Image,
    /// A blockquote section (> text)
    Blockquote,
}

impl ContentType {
    /// Get a short label for display (e.g., "H1", "CODE", "TABLE")
    #[allow(dead_code)] // Public API for outline display customization
    pub fn label(&self) -> &'static str {
        match self {
            ContentType::Heading(1) => "H1",
            ContentType::Heading(2) => "H2",
            ContentType::Heading(3) => "H3",
            ContentType::Heading(4) => "H4",
            ContentType::Heading(5) => "H5",
            ContentType::Heading(_) => "H6",
            ContentType::CodeBlock => "</>",
            ContentType::MermaidDiagram => "◇",
            ContentType::Table => "⊞",
            ContentType::Image => "▣",
            ContentType::Blockquote => "❝",
        }
    }

    /// Get the heading level if this is a heading, otherwise None
    pub fn heading_level(&self) -> Option<u8> {
        match self {
            ContentType::Heading(level) => Some(*level),
            _ => None,
        }
    }

    /// Check if this is a heading type
    pub fn is_heading(&self) -> bool {
        matches!(self, ContentType::Heading(_))
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// OutlineItem
// ─────────────────────────────────────────────────────────────────────────────

/// Represents a single item in the document outline.
///
/// Can be a heading (H1-H6) or a content block (code, Mermaid, table, image, blockquote).
#[derive(Debug, Clone, PartialEq)]
pub struct OutlineItem {
    /// Unique stable ID for this item (index + hash of title)
    pub id: String,
    /// The type of content this item represents
    pub content_type: ContentType,
    /// Heading level (1-6 for H1-H6, 0 for non-headings)
    /// Kept for backwards compatibility - use content_type for new code
    pub level: u8,
    /// The display text (heading text or content description)
    pub title: String,
    /// Line number in the source document (1-indexed)
    pub line: usize,
    /// Character offset in the source document
    pub char_offset: usize,
    /// Whether this section is collapsed in the outline panel
    pub collapsed: bool,
}

impl OutlineItem {
    /// Create a new heading outline item.
    pub fn new(level: u8, title: String, line: usize, char_offset: usize, index: usize) -> Self {
        // Generate stable ID from index and title hash
        let mut hasher = DefaultHasher::new();
        title.hash(&mut hasher);
        let hash = hasher.finish();
        let id = format!("h{}-{:x}", index, hash & 0xFFFF);

        Self {
            id,
            content_type: ContentType::Heading(level),
            level,
            title,
            line,
            char_offset,
            collapsed: false,
        }
    }

    /// Create a new content block outline item.
    pub fn new_content(
        content_type: ContentType,
        title: String,
        line: usize,
        char_offset: usize,
        index: usize,
    ) -> Self {
        // Generate stable ID from index, content type, and title hash
        let mut hasher = DefaultHasher::new();
        title.hash(&mut hasher);
        let type_prefix = match content_type {
            ContentType::Heading(l) => format!("h{}", l),
            ContentType::CodeBlock => "code".to_string(),
            ContentType::MermaidDiagram => "mermaid".to_string(),
            ContentType::Table => "table".to_string(),
            ContentType::Image => "img".to_string(),
            ContentType::Blockquote => "quote".to_string(),
        };
        let hash = hasher.finish();
        let id = format!("{}{}-{:x}", type_prefix, index, hash & 0xFFFF);

        // For backwards compatibility, set level based on content type
        let level = match content_type {
            ContentType::Heading(l) => l,
            _ => 0, // Non-headings have level 0
        };

        Self {
            id,
            content_type,
            level,
            title,
            line,
            char_offset,
            collapsed: false,
        }
    }

    /// Get the indentation level (0 for H1, 1 for H2, etc.)
    /// Content blocks always return 0 (no indentation).
    pub fn indent_level(&self) -> usize {
        match self.content_type {
            ContentType::Heading(level) => (level.saturating_sub(1)) as usize,
            _ => 0,
        }
    }

    /// Check if this item is a heading
    pub fn is_heading(&self) -> bool {
        self.content_type.is_heading()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// DocumentOutline
// ─────────────────────────────────────────────────────────────────────────────

/// The type of outline (determines how items are labeled).
#[derive(Debug, Clone, PartialEq, Default)]
pub enum OutlineType {
    /// Markdown document outline (H1-H6 headings)
    #[default]
    Markdown,
    /// Structured data statistics (JSON/YAML/TOML)
    Structured(StructuredStats),
}

/// Statistics for structured data files (JSON/YAML/TOML).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StructuredStats {
    /// Total number of keys/properties
    pub total_keys: usize,
    /// Total number of arrays
    pub array_count: usize,
    /// Total number of objects
    pub object_count: usize,
    /// Total number of values (all leaf nodes)
    pub value_count: usize,
    /// Maximum nesting depth
    pub max_depth: usize,
    /// Count of string values
    pub string_count: usize,
    /// Count of number values (int + float)
    pub number_count: usize,
    /// Count of boolean values
    pub bool_count: usize,
    /// Count of null values
    pub null_count: usize,
    /// Total array items across all arrays
    pub total_array_items: usize,
    /// File format name
    pub format_name: String,
    /// Whether parsing succeeded
    pub parse_success: bool,
    /// Parse error message (if any)
    pub parse_error: Option<String>,
}

/// A complete document outline containing all headings.
#[derive(Debug, Clone, Default)]
pub struct DocumentOutline {
    /// All heading items in document order
    pub items: Vec<OutlineItem>,
    /// Total heading count
    pub heading_count: usize,
    /// Estimated reading time in minutes
    pub estimated_read_time: u32,
    /// The type of outline (markdown or structured)
    pub outline_type: OutlineType,
}

impl DocumentOutline {
    /// Create a new empty outline.
    pub fn new() -> Self {
        Self::default()
    }

    /// Check if the outline is empty.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Get the number of headings at each level.
    #[allow(dead_code)]
    pub fn level_counts(&self) -> [usize; 6] {
        let mut counts = [0usize; 6];
        for item in &self.items {
            if item.level >= 1 && item.level <= 6 {
                counts[(item.level - 1) as usize] += 1;
            }
        }
        counts
    }

    /// Get a summary string like "3 H1, 5 H2, 2 H3"
    #[allow(dead_code)]
    pub fn summary(&self) -> String {
        let counts = self.level_counts();
        let mut parts = Vec::new();
        for (i, &count) in counts.iter().enumerate() {
            if count > 0 {
                parts.push(format!("{} H{}", count, i + 1));
            }
        }
        if parts.is_empty() {
            "No headings".to_string()
        } else {
            parts.join(", ")
        }
    }

    /// Find the index of the heading that contains the given line.
    ///
    /// Returns the index of the heading whose section contains the line,
    /// or None if the line is before any heading.
    pub fn find_current_section(&self, line: usize) -> Option<usize> {
        // Find the last heading that starts at or before the given line
        let mut result = None;
        for (i, item) in self.items.iter().enumerate() {
            if item.line <= line {
                result = Some(i);
            } else {
                break;
            }
        }
        result
    }

    /// Toggle the collapsed state of an item by ID.
    pub fn toggle_collapsed(&mut self, id: &str) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.collapsed = !item.collapsed;
        }
    }

    /// Check if a heading should be visible based on parent collapsed state.
    pub fn is_visible(&self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }

        let target_level = self.items[index].level;

        // Check all preceding items to see if any ancestor is collapsed
        // We need to check ALL ancestors, not just the immediate parent
        let mut check_level = target_level;

        for i in (0..index).rev() {
            let item = &self.items[i];

            // Only consider items at a higher level in the hierarchy (lower level number)
            if item.level < check_level {
                // This is an ancestor - if it's collapsed, we're hidden
                if item.collapsed {
                    return false;
                }
                // Update check_level to continue checking higher ancestors
                check_level = item.level;
            }
        }
        true
    }

    /// Check if a heading has children (lower-level headings after it).
    pub fn has_children(&self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }

        let current_level = self.items[index].level;

        // Check if the next item exists and has a higher level (lower heading)
        if let Some(next) = self.items.get(index + 1) {
            return next.level > current_level;
        }
        false
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Outline Extraction Functions
// ─────────────────────────────────────────────────────────────────────────────

/// Extract headings and content blocks from raw markdown text.
///
/// This function parses the source text directly to find:
/// - ATX-style headings (# Heading)
/// - Fenced code blocks (```) and Mermaid diagrams (```mermaid)
/// - Markdown tables (lines with | separators)
/// - Images (![alt](url))
/// - Blockquotes (> text)
///
/// # Arguments
///
/// * `text` - The raw markdown text to parse
///
/// # Returns
///
/// A `DocumentOutline` containing all extracted items.
#[derive(Default)]
struct OutlineScan {
    items: Vec<OutlineItem>,
    in_code_block: bool,
    code_block_start_line: Option<usize>,
    code_block_start_offset: Option<usize>,
    code_block_is_mermaid: bool,
    in_blockquote: bool,
    blockquote_start_line: Option<usize>,
    blockquote_start_offset: Option<usize>,
    in_table: bool,
    table_start_line: Option<usize>,
    table_start_offset: Option<usize>,
}

impl OutlineScan {
    fn push_line(&mut self, line_num: usize, line: &str, char_offset: usize) {
        let trimmed = line.trim();

        if trimmed.starts_with("```") {
            if !self.in_code_block {
                self.in_code_block = true;
                self.code_block_start_line = Some(line_num);
                self.code_block_start_offset = Some(char_offset);

                let lang = trimmed.trim_start_matches('`').trim();
                self.code_block_is_mermaid = lang.eq_ignore_ascii_case("mermaid");
            } else {
                // Ending a code block - add the item
                if let (Some(start_line), Some(start_offset)) =
                    (self.code_block_start_line, self.code_block_start_offset)
                {
                    let content_type = if self.code_block_is_mermaid {
                        ContentType::MermaidDiagram
                    } else {
                        ContentType::CodeBlock
                    };

                    // Generate a title from the code block
                    let title = if self.code_block_is_mermaid {
                        "Mermaid diagram".to_string()
                    } else {
                        format!("Code block (line {})", start_line)
                    };

                    self.items.push(OutlineItem::new_content(
                        content_type,
                        title,
                        start_line,
                        start_offset,
                        self.items.len(),
                    ));
                }

                self.in_code_block = false;
                self.code_block_start_line = None;
                self.code_block_start_offset = None;
                self.code_block_is_mermaid = false;
            }
        } else if !self.in_code_block {
            // Only process other content when not in a code block

            // Check for ATX-style headings: # Heading
            if let Some(heading) = parse_atx_heading(line) {
                finalize_blockquote(
                    &mut self.items,
                    &mut self.in_blockquote,
                    &mut self.blockquote_start_line,
                    &mut self.blockquote_start_offset,
                );
                finalize_table(
                    &mut self.items,
                    &mut self.in_table,
                    &mut self.table_start_line,
                    &mut self.table_start_offset,
                );

                self.items.push(OutlineItem::new(
                    heading.0,
                    heading.1,
                    line_num,
                    char_offset,
                    self.items.len(),
                ));
            } else if let Some(image_title) = parse_image(trimmed) {
                finalize_blockquote(
                    &mut self.items,
                    &mut self.in_blockquote,
                    &mut self.blockquote_start_line,
                    &mut self.blockquote_start_offset,
                );
                finalize_table(
                    &mut self.items,
                    &mut self.in_table,
                    &mut self.table_start_line,
                    &mut self.table_start_offset,
                );

                self.items.push(OutlineItem::new_content(
                    ContentType::Image,
                    image_title,
                    line_num,
                    char_offset,
                    self.items.len(),
                ));
            } else if is_table_line(trimmed) {
                if !self.in_table {
                    self.in_table = true;
                    self.table_start_line = Some(line_num);
                    self.table_start_offset = Some(char_offset);
                }
            } else if trimmed.starts_with('>') {
                finalize_table(
                    &mut self.items,
                    &mut self.in_table,
                    &mut self.table_start_line,
                    &mut self.table_start_offset,
                );

                if !self.in_blockquote {
                    self.in_blockquote = true;
                    self.blockquote_start_line = Some(line_num);
                    self.blockquote_start_offset = Some(char_offset);
                }
            } else {
                if self.in_blockquote && !trimmed.is_empty() {
                    finalize_blockquote(
                        &mut self.items,
                        &mut self.in_blockquote,
                        &mut self.blockquote_start_line,
                        &mut self.blockquote_start_offset,
                    );
                }
                if self.in_table {
                    finalize_table(
                        &mut self.items,
                        &mut self.in_table,
                        &mut self.table_start_line,
                        &mut self.table_start_offset,
                    );
                }
            }
        }
    }

    fn finish(mut self, word_count: usize) -> DocumentOutline {
        finalize_blockquote(
            &mut self.items,
            &mut self.in_blockquote,
            &mut self.blockquote_start_line,
            &mut self.blockquote_start_offset,
        );
        finalize_table(
            &mut self.items,
            &mut self.in_table,
            &mut self.table_start_line,
            &mut self.table_start_offset,
        );

        let heading_count = self.items.iter().filter(|i| i.is_heading()).count();
        let estimated_read_time = ((word_count as f32 / 200.0).ceil() as u32).max(1);

        DocumentOutline {
            heading_count,
            items: self.items,
            estimated_read_time,
            outline_type: OutlineType::Markdown,
        }
    }
}

/// Extract headings and content blocks from raw markdown text.
///
/// Small files keep this `&str` path, including the `\n`-based character
/// offsets. Large files use [`extract_outline_from_buffer`].
pub fn extract_outline(text: &str) -> DocumentOutline {
    let line_offsets: Vec<usize> = {
        let mut offsets = vec![0];
        for (i, ch) in text.chars().enumerate() {
            if ch == '\n' {
                offsets.push(i + 1);
            }
        }
        offsets
    };

    let mut scan = OutlineScan::default();
    for (line_idx, line) in text.lines().enumerate() {
        let char_offset = line_offsets.get(line_idx).copied().unwrap_or(0);
        scan.push_line(line_idx + 1, line, char_offset);
    }
    scan.finish(text.split_whitespace().count())
}

/// Outline scan over rope lines. Does not build a document `String`.
pub fn extract_outline_from_buffer(buffer: &super::ferrite::TextBuffer) -> DocumentOutline {
    let mut scan = OutlineScan::default();
    let mut words = 0usize;
    let count = buffer.logical_line_count();
    for index in 0..count {
        let char_offset = buffer.line_to_char(index);
        buffer.with_logical_line(index, |line| {
            words += line.split_whitespace().count();
            scan.push_line(index + 1, line, char_offset);
        });
    }
    scan.finish(words)
}

/// Helper to finalize a blockquote and add it to items
fn finalize_blockquote(
    items: &mut Vec<OutlineItem>,
    in_blockquote: &mut bool,
    start_line: &mut Option<usize>,
    start_offset: &mut Option<usize>,
) {
    if *in_blockquote {
        if let (Some(line), Some(offset)) = (*start_line, *start_offset) {
            items.push(OutlineItem::new_content(
                ContentType::Blockquote,
                format!("Blockquote (line {})", line),
                line,
                offset,
                items.len(),
            ));
        }
        *in_blockquote = false;
        *start_line = None;
        *start_offset = None;
    }
}

/// Helper to finalize a table and add it to items
fn finalize_table(
    items: &mut Vec<OutlineItem>,
    in_table: &mut bool,
    start_line: &mut Option<usize>,
    start_offset: &mut Option<usize>,
) {
    if *in_table {
        if let (Some(line), Some(offset)) = (*start_line, *start_offset) {
            items.push(OutlineItem::new_content(
                ContentType::Table,
                format!("Table (line {})", line),
                line,
                offset,
                items.len(),
            ));
        }
        *in_table = false;
        *start_line = None;
        *start_offset = None;
    }
}

/// Check if a line is part of a markdown table
fn is_table_line(line: &str) -> bool {
    // A table line starts with | and contains at least one more |
    if line.starts_with('|') {
        return line.matches('|').count() >= 2;
    }
    // Also check for tables without leading |, like: col1 | col2
    if line.contains('|') && !line.starts_with('>') {
        let parts: Vec<&str> = line.split('|').collect();
        return parts.len() >= 2 && parts.iter().all(|p| !p.trim().is_empty() || p.is_empty());
    }
    false
}

/// Parse an image from a line, returning the alt text or URL as title
fn parse_image(line: &str) -> Option<String> {
    // Look for ![alt](url) pattern
    if let Some(start) = line.find("![") {
        if let Some(mid) = line[start..].find("](") {
            let mid_pos = start + mid;
            if let Some(end) = line[mid_pos + 2..].find(')') {
                let alt_text = &line[start + 2..mid_pos];
                let url = &line[mid_pos + 2..mid_pos + 2 + end];

                // Use alt text if available, otherwise use filename from URL
                let title = if !alt_text.is_empty() {
                    alt_text.to_string()
                } else {
                    // Extract filename from URL
                    url.rsplit('/').next().unwrap_or("Image").to_string()
                };

                return Some(title);
            }
        }
    }
    None
}

/// Extract outline from content, automatically detecting file type.
///
/// For markdown files, extracts headings.
/// For JSON/YAML/TOML files, extracts the structure (top-level keys and nested objects).
///
/// # Arguments
///
/// * `text` - The file content
/// * `file_path` - Optional file path for type detection
///
/// # Returns
///
/// A `DocumentOutline` appropriate for the file type.
pub fn extract_outline_for_file(text: &str, file_path: Option<&Path>) -> DocumentOutline {
    // Detect file type from path
    if let Some(path) = file_path {
        if let Some(file_type) = get_structured_file_type(path) {
            return extract_structured_outline(text, file_type);
        }
    }

    // Default to markdown outline
    extract_outline(text)
}

/// Outline and stats for one tab.
///
/// `update_outline_if_needed` calls this. Files at or above the large-file
/// threshold never materialize a document `String`. CSV, TSV, image, PDF,
/// JSON, YAML, and TOML get an empty outline. Markdown walks rope lines.
/// Smaller files keep [`extract_outline_for_file`].
pub fn outline_for_tab(
    document: &super::ferrite::TextBuffer,
    file_type: crate::state::FileType,
    path: Option<&Path>,
    memory_large: bool,
) -> (DocumentOutline, Option<super::stats::DocumentStats>) {
    use crate::state::FileType;

    if memory_large {
        return match file_type {
            FileType::Csv
            | FileType::Tsv
            | FileType::Image
            | FileType::Pdf
            | FileType::Json
            | FileType::Yaml
            | FileType::Toml => (DocumentOutline::new(), None),
            FileType::Markdown => (
                extract_outline_from_buffer(document),
                Some(super::stats::DocumentStats::from_buffer(document)),
            ),
            FileType::Unknown => (extract_outline_from_buffer(document), None),
        };
    }

    let text = document.materialize_full_string();
    let outline = extract_outline_for_file(&text, path);
    let stats = if matches!(outline.outline_type, OutlineType::Markdown) {
        Some(super::stats::DocumentStats::from_text(&text))
    } else {
        None
    };
    (outline, stats)
}

/// Extract outline from structured files (JSON, YAML, TOML).
///
/// This parses the content and computes statistics about the structure.
fn extract_structured_outline(
    text: &str,
    file_type: crate::markdown::tree_viewer::StructuredFileType,
) -> DocumentOutline {
    use crate::markdown::tree_viewer::parse_structured_content;

    let format_name = file_type.display_name().to_string();

    // Try to parse the content
    let tree = match parse_structured_content(text, file_type) {
        Ok(tree) => tree,
        Err(e) => {
            // On parse error, return stats with error info
            let stats = StructuredStats {
                format_name,
                parse_success: false,
                parse_error: Some(e.message),
                ..Default::default()
            };
            return DocumentOutline {
                heading_count: 0,
                items: Vec::new(),
                estimated_read_time: 0,
                outline_type: OutlineType::Structured(stats),
            };
        }
    };

    // Compute statistics from the tree
    let mut stats = StructuredStats {
        format_name,
        parse_success: true,
        ..Default::default()
    };
    compute_tree_stats(&tree, &mut stats, 1);

    DocumentOutline {
        heading_count: 0,
        items: Vec::new(),
        estimated_read_time: 0,
        outline_type: OutlineType::Structured(stats),
    }
}

/// Recursively compute statistics from a tree node.
fn compute_tree_stats(
    node: &crate::markdown::tree_viewer::TreeNode,
    stats: &mut StructuredStats,
    depth: usize,
) {
    use crate::markdown::tree_viewer::TreeNode;

    // Update max depth
    if depth > stats.max_depth {
        stats.max_depth = depth;
    }

    match node {
        TreeNode::Object(obj) => {
            stats.object_count += 1;
            stats.total_keys += obj.len();
            for (_, value) in obj {
                compute_tree_stats(value, stats, depth + 1);
            }
        }
        TreeNode::Array(arr) => {
            stats.array_count += 1;
            stats.total_array_items += arr.len();
            for item in arr {
                compute_tree_stats(item, stats, depth + 1);
            }
        }
        TreeNode::String(_) => {
            stats.value_count += 1;
            stats.string_count += 1;
        }
        TreeNode::Integer(_) | TreeNode::Float(_) => {
            stats.value_count += 1;
            stats.number_count += 1;
        }
        TreeNode::Bool(_) => {
            stats.value_count += 1;
            stats.bool_count += 1;
        }
        TreeNode::Null => {
            stats.value_count += 1;
            stats.null_count += 1;
        }
    }
}

/// Parse an ATX-style heading from a line.
///
/// Returns Some((level, title)) if the line is a heading, None otherwise.
fn parse_atx_heading(line: &str) -> Option<(u8, String)> {
    let trimmed = line.trim_start();

    // Must start with #
    if !trimmed.starts_with('#') {
        return None;
    }

    // Count the number of # characters
    let hash_count = trimmed.chars().take_while(|&c| c == '#').count();

    // Must be 1-6 hashes
    if hash_count == 0 || hash_count > 6 {
        return None;
    }

    // Get the rest of the line after the hashes
    let rest = &trimmed[hash_count..];

    // Must have a space after the hashes (or be empty for a valid heading)
    if !rest.is_empty() && !rest.starts_with(' ') && !rest.starts_with('\t') {
        return None;
    }

    // Extract the heading text, stripping leading/trailing whitespace
    // Also strip trailing # characters (optional closing syntax)
    let title = rest.trim().trim_end_matches('#').trim().to_string();

    // Unescape backslash escapes before inline formatting strip (mask → strip → restore).
    let clean_title = clean_heading_title(&title);
    let clean_title = crate::markdown::strip_github_inline_html_plain(&clean_title);

    Some((hash_count as u8, clean_title))
}

/// Clean heading display text: resolve backslash escapes, then strip inline markdown.
fn clean_heading_title(title: &str) -> String {
    let (masked_title, escaped_chars) = mask_backslash_escapes(title);
    restore_backslash_escapes(&strip_inline_formatting(&masked_title), &escaped_chars)
}

/// Unescape CommonMark backslash-escaped ASCII punctuation.
///
/// When `\` precedes an ASCII punctuation character, emit only the punctuation.
/// Otherwise the backslash is preserved.
#[allow(dead_code)] // Production uses [`clean_heading_title`]; tested directly in unit tests.
fn unescape_backslashes(text: &str) -> String {
    let (masked, escaped) = mask_backslash_escapes(text);
    restore_backslash_escapes(&masked, &escaped)
}

/// Replace `\` + escapable punctuation with placeholders for safe formatting strip.
fn mask_backslash_escapes(text: &str) -> (String, Vec<char>) {
    const ESCAPE_MARKER_BASE: char = '\u{E000}';

    let mut masked = String::with_capacity(text.len());
    let mut escaped_chars = Vec::new();
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(&next) = chars.peek() {
                if is_backslash_escapable(next) {
                    chars.next();
                    let idx = escaped_chars.len();
                    escaped_chars.push(next);
                    masked.push(
                        char::from_u32(ESCAPE_MARKER_BASE as u32 + idx as u32)
                            .unwrap_or(ESCAPE_MARKER_BASE),
                    );
                    continue;
                }
            }
        }
        masked.push(c);
    }

    (masked, escaped_chars)
}

/// Restore placeholders produced by [`mask_backslash_escapes`].
fn restore_backslash_escapes(masked: &str, escaped_chars: &[char]) -> String {
    const ESCAPE_MARKER_BASE: char = '\u{E000}';

    let mut result = String::with_capacity(masked.len());

    for c in masked.chars() {
        let code = c as u32;
        if (ESCAPE_MARKER_BASE as u32..=ESCAPE_MARKER_BASE as u32 + 0xFF).contains(&code) {
            let idx = (code - ESCAPE_MARKER_BASE as u32) as usize;
            if let Some(&escaped) = escaped_chars.get(idx) {
                result.push(escaped);
            }
        } else {
            result.push(c);
        }
    }

    result
}

fn is_backslash_escapable(c: char) -> bool {
    matches!(
        c,
        '!' | '"'
            | '#'
            | '$'
            | '%'
            | '&'
            | '\''
            | '('
            | ')'
            | '*'
            | '+'
            | ','
            | '-'
            | '.'
            | '/'
            | ':'
            | ';'
            | '<'
            | '='
            | '>'
            | '?'
            | '@'
            | '['
            | '\\'
            | ']'
            | '^'
            | '_'
            | '`'
            | '{'
            | '|'
            | '}'
            | '~'
    )
}

/// Strip common inline markdown formatting from text.
///
/// Removes: **bold**, *italic*, `code`, ~~strikethrough~~, [links](url)
fn strip_inline_formatting(text: &str) -> String {
    let mut result = text.to_string();

    // Remove bold (**text** or __text__)
    result = remove_wrapper(&result, "**");
    result = remove_wrapper(&result, "__");

    // Remove italic (*text* or _text_) - be careful with word_like_this
    // Only remove single * or _ when they wrap text
    result = remove_single_wrapper(&result, '*');
    result = remove_single_wrapper(&result, '_');

    // Remove inline code (`text`)
    result = remove_wrapper(&result, "`");

    // Remove strikethrough (~~text~~)
    result = remove_wrapper(&result, "~~");

    // Remove link syntax [text](url) -> text
    result = remove_links(&result);

    // Remove image syntax ![alt](url) -> alt
    result = remove_images(&result);

    result
}

/// Remove a symmetric wrapper like ** or ~~
fn remove_wrapper(text: &str, wrapper: &str) -> String {
    let mut result = text.to_string();
    let len = wrapper.len();

    while let Some(start) = result.find(wrapper) {
        if let Some(end) = result[start + len..].find(wrapper) {
            let end_pos = start + len + end;
            let inner = &result[start + len..end_pos];
            result = format!("{}{}{}", &result[..start], inner, &result[end_pos + len..]);
        } else {
            break;
        }
    }
    result
}

/// Remove single character wrapper like * or _
fn remove_single_wrapper(text: &str, wrapper: char) -> String {
    let mut result = String::new();
    let mut chars = text.chars().peekable();
    let mut in_wrapper = false;

    while let Some(c) = chars.next() {
        if c == wrapper {
            // Check if this is likely a delimiter
            let prev_is_space = result
                .chars()
                .last()
                .map(|c| c.is_whitespace())
                .unwrap_or(true);
            let next_is_space = chars.peek().map(|c| c.is_whitespace()).unwrap_or(true);

            // Only treat as wrapper if it's at a word boundary
            if !in_wrapper && (prev_is_space || result.is_empty()) && !next_is_space {
                in_wrapper = true;
            } else if in_wrapper && (next_is_space || chars.peek().is_none()) {
                in_wrapper = false;
            } else {
                result.push(c);
            }
        } else {
            result.push(c);
        }
    }
    result
}

/// Remove markdown links [text](url) -> text
fn remove_links(text: &str) -> String {
    let mut result = text.to_string();

    // Simple pattern matching for [text](url)
    while let Some(start) = result.find('[') {
        if let Some(mid) = result[start..].find("](") {
            let mid_pos = start + mid;
            if let Some(end) = result[mid_pos + 2..].find(')') {
                let end_pos = mid_pos + 2 + end;
                let link_text = &result[start + 1..mid_pos];
                result = format!(
                    "{}{}{}",
                    &result[..start],
                    link_text,
                    &result[end_pos + 1..]
                );
                continue;
            }
        }
        break;
    }
    result
}

/// Remove markdown images ![alt](url) -> alt
fn remove_images(text: &str) -> String {
    let mut result = text.to_string();

    // Simple pattern matching for ![alt](url)
    while let Some(start) = result.find("![") {
        if let Some(mid) = result[start..].find("](") {
            let mid_pos = start + mid;
            if let Some(end) = result[mid_pos + 2..].find(')') {
                let end_pos = mid_pos + 2 + end;
                let alt_text = &result[start + 2..mid_pos];
                result = format!("{}{}{}", &result[..start], alt_text, &result[end_pos + 1..]);
                continue;
            }
        }
        break;
    }
    result
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ─────────────────────────────────────────────────────────────────────────
    // Basic Heading Extraction Tests
    // ─────────────────────────────────────────────────────────────────────────

    #[test]
    fn test_empty_document() {
        let outline = extract_outline("");
        assert!(outline.is_empty());
        assert_eq!(outline.heading_count, 0);
    }

    #[test]
    fn test_single_h1() {
        let outline = extract_outline("# Hello World");
        assert_eq!(outline.items.len(), 1);
        assert_eq!(outline.items[0].level, 1);
        assert_eq!(outline.items[0].title, "Hello World");
        assert_eq!(outline.items[0].line, 1);
    }

    #[test]
    fn test_multiple_headings() {
        let text = "# Title\n\n## Section 1\n\nSome text\n\n## Section 2\n\n### Subsection";
        let outline = extract_outline(text);

        assert_eq!(outline.items.len(), 4);
        assert_eq!(outline.items[0].level, 1);
        assert_eq!(outline.items[0].title, "Title");
        assert_eq!(outline.items[1].level, 2);
        assert_eq!(outline.items[1].title, "Section 1");
        assert_eq!(outline.items[2].level, 2);
        assert_eq!(outline.items[2].title, "Section 2");
        assert_eq!(outline.items[3].level, 3);
        assert_eq!(outline.items[3].title, "Subsection");
    }

    #[test]
    fn test_all_heading_levels() {
        let text = "# H1\n## H2\n### H3\n#### H4\n##### H5\n###### H6";
        let outline = extract_outline(text);

        assert_eq!(outline.items.len(), 6);
        for (i, item) in outline.items.iter().enumerate() {
            assert_eq!(item.level, (i + 1) as u8);
        }
    }

    #[test]
    fn test_heading_with_trailing_hashes() {
        let outline = extract_outline("## Heading ##");
        assert_eq!(outline.items[0].title, "Heading");
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Inline Formatting Stripping Tests
    // ─────────────────────────────────────────────────────────────────────────

    #[test]
    fn test_heading_with_bold() {
        let outline = extract_outline("# **Bold** Heading");
        assert_eq!(outline.items[0].title, "Bold Heading");
    }

    #[test]
    fn test_heading_with_italic() {
        let outline = extract_outline("# *Italic* Heading");
        assert_eq!(outline.items[0].title, "Italic Heading");
    }

    #[test]
    fn test_heading_with_code() {
        let outline = extract_outline("# Heading with `code`");
        assert_eq!(outline.items[0].title, "Heading with code");
    }

    #[test]
    fn test_heading_with_link() {
        let outline = extract_outline("# Heading with [link](http://example.com)");
        assert_eq!(outline.items[0].title, "Heading with link");
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Backslash Unescape Tests
    // ─────────────────────────────────────────────────────────────────────────

    #[test]
    fn test_heading_with_escaped_dots() {
        let outline = extract_outline("## 1\\.3\\.1 Title");
        assert_eq!(outline.items[0].title, "1.3.1 Title");
    }

    #[test]
    fn test_heading_with_escaped_asterisks() {
        let outline = extract_outline("## \\*literal asterisks\\*");
        assert_eq!(outline.items[0].title, "*literal asterisks*");
    }

    #[test]
    fn test_heading_with_escaped_backslashes() {
        let outline = extract_outline("## C:\\\\temp\\\\file");
        assert_eq!(outline.items[0].title, "C:\\temp\\file");
    }

    #[test]
    fn test_heading_with_backslash_before_non_punctuation() {
        let outline = extract_outline("## backslash before letter\\n");
        assert_eq!(outline.items[0].title, "backslash before letter\\n");
    }

    #[test]
    fn test_heading_with_inline_html_br_and_kbd() {
        let br = parse_atx_heading("## Phase 1 - <br> line breaks").unwrap();
        assert_eq!(br.1, "Phase 1 - line breaks");

        let kbd = parse_atx_heading("## Press <kbd>Ctrl</kbd>").unwrap();
        assert_eq!(kbd.1, "Press Ctrl");
    }

    fn test_heading_without_escapes_unchanged() {
        let outline = extract_outline("## no escapes here");
        assert_eq!(outline.items[0].title, "no escapes here");
    }

    #[test]
    fn test_heading_multiple_indexed_escapes_restore() {
        let outline = extract_outline(r"## \*a\* \*b\* \*c\*");
        assert_eq!(outline.items[0].title, "*a* *b* *c*");
    }

    #[test]
    fn restore_backslash_escapes_survives_stripped_placeholder() {
        const ESCAPE_MARKER_BASE: char = '\u{E000}';
        let p0 = ESCAPE_MARKER_BASE;
        let p2 = char::from_u32(ESCAPE_MARKER_BASE as u32 + 2).unwrap();
        // Simulate inline formatting strip removing the index-1 placeholder.
        let masked = format!("{p0}mid{p2}");
        let escaped = vec!['*', 'b', '*'];
        assert_eq!(restore_backslash_escapes(&masked, &escaped), "*mid*");
    }

    #[test]
    fn test_unescape_backslashes() {
        assert_eq!(unescape_backslashes(r"1\.3\.1 Title"), "1.3.1 Title");
        assert_eq!(
            unescape_backslashes(r"\*literal asterisks\*"),
            "*literal asterisks*"
        );
        assert_eq!(unescape_backslashes(r"C:\\temp\\file"), "C:\\temp\\file");
        assert_eq!(
            unescape_backslashes(r"backslash before letter\n"),
            r"backslash before letter\n"
        );
        assert_eq!(unescape_backslashes("no escapes here"), "no escapes here");
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Edge Cases
    // ─────────────────────────────────────────────────────────────────────────

    #[test]
    fn test_not_a_heading_no_space() {
        let outline = extract_outline("#NotAHeading");
        assert!(outline.is_empty());
    }

    #[test]
    fn test_not_a_heading_in_code_block() {
        // Headings inside code blocks should NOT be extracted
        let text = "```\n# Not a heading\n```";
        let outline = extract_outline(text);

        // Should only have the code block, not the fake heading inside
        assert_eq!(outline.heading_count, 0, "Should have no headings");
        assert_eq!(outline.items.len(), 1, "Should have 1 code block");
        assert!(matches!(
            outline.items[0].content_type,
            ContentType::CodeBlock
        ));
    }

    #[test]
    fn test_heading_with_leading_whitespace() {
        // Leading whitespace should be trimmed
        let outline = extract_outline("  # Heading with indent");
        assert_eq!(outline.items.len(), 1);
        assert_eq!(outline.items[0].title, "Heading with indent");
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Outline Helper Method Tests
    // ─────────────────────────────────────────────────────────────────────────

    #[test]
    fn test_level_counts() {
        let text = "# H1\n## H2\n## H2\n### H3";
        let outline = extract_outline(text);
        let counts = outline.level_counts();

        assert_eq!(counts[0], 1); // H1
        assert_eq!(counts[1], 2); // H2
        assert_eq!(counts[2], 1); // H3
        assert_eq!(counts[3], 0); // H4
    }

    #[test]
    fn test_summary() {
        let text = "# H1\n## H2\n## H2";
        let outline = extract_outline(text);
        let summary = outline.summary();

        assert!(summary.contains("1 H1"));
        assert!(summary.contains("2 H2"));
    }

    #[test]
    fn test_find_current_section() {
        let text = "# Title\n\nText\n\n## Section\n\nMore text";
        let outline = extract_outline(text);

        // Line 1 is the title
        assert_eq!(outline.find_current_section(1), Some(0));
        // Line 3 is still in Title section
        assert_eq!(outline.find_current_section(3), Some(0));
        // Line 5 is Section
        assert_eq!(outline.find_current_section(5), Some(1));
        // Line 7 is still in Section
        assert_eq!(outline.find_current_section(7), Some(1));
        // Before any heading
        assert_eq!(outline.find_current_section(0), None);
    }

    #[test]
    fn test_has_children() {
        let text = "# Title\n## Child\n### Grandchild\n## Sibling";
        let outline = extract_outline(text);

        assert!(outline.has_children(0)); // Title has Child
        assert!(outline.has_children(1)); // Child has Grandchild
        assert!(!outline.has_children(2)); // Grandchild has no children
        assert!(!outline.has_children(3)); // Sibling is last
    }

    #[test]
    fn test_visibility_with_collapsed() {
        let text = "# Title\n## Child\n### Grandchild";
        let mut outline = extract_outline(text);

        // Initially all visible
        assert!(outline.is_visible(0));
        assert!(outline.is_visible(1));
        assert!(outline.is_visible(2));

        // Collapse Title
        outline.items[0].collapsed = true;

        assert!(outline.is_visible(0)); // Title still visible
        assert!(!outline.is_visible(1)); // Child hidden
        assert!(!outline.is_visible(2)); // Grandchild hidden
    }

    #[test]
    fn test_visibility_siblings_with_collapsed_parent() {
        // This tests the bug where siblings weren't hidden when parent was collapsed
        let text = "## Parent\n### Child1\n### Child2\n### Child3\n## Sibling";
        let mut outline = extract_outline(text);

        // Index 0: ## Parent (level 2)
        // Index 1: ### Child1 (level 3)
        // Index 2: ### Child2 (level 3)
        // Index 3: ### Child3 (level 3)
        // Index 4: ## Sibling (level 2)
        assert_eq!(outline.items.len(), 5);

        // Initially all visible
        for i in 0..5 {
            assert!(
                outline.is_visible(i),
                "Item {} should be visible initially",
                i
            );
        }

        // Collapse Parent - all children should be hidden, sibling should be visible
        outline.items[0].collapsed = true;

        assert!(outline.is_visible(0), "Parent should still be visible");
        assert!(!outline.is_visible(1), "Child1 should be hidden");
        assert!(
            !outline.is_visible(2),
            "Child2 should be hidden (bug was here!)"
        );
        assert!(!outline.is_visible(3), "Child3 should be hidden");
        assert!(outline.is_visible(4), "Sibling should still be visible");
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Estimated Reading Time Tests
    // ─────────────────────────────────────────────────────────────────────────

    #[test]
    fn test_estimated_read_time() {
        // ~400 words should be ~2 minutes
        let words: Vec<&str> = std::iter::repeat("word").take(400).collect();
        let text = format!("# Title\n\n{}", words.join(" "));
        let outline = extract_outline(&text);

        assert!(outline.estimated_read_time >= 2);
    }

    #[test]
    fn test_estimated_read_time_minimum() {
        let outline = extract_outline("# Short");
        assert_eq!(outline.estimated_read_time, 1); // Minimum 1 minute
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Structured File Outline Tests
    // ─────────────────────────────────────────────────────────────────────────

    #[test]
    fn test_extract_outline_for_json_file() {
        use std::path::Path;

        let json = r#"{
            "name": "test",
            "version": "1.0",
            "dependencies": {
                "foo": "1.0",
                "bar": "2.0"
            }
        }"#;

        let outline = extract_outline_for_file(json, Some(Path::new("package.json")));

        // Should be structured type with statistics
        match &outline.outline_type {
            OutlineType::Structured(stats) => {
                assert!(stats.parse_success);
                assert_eq!(stats.format_name, "JSON");
                assert_eq!(stats.object_count, 2); // Root + dependencies
                assert_eq!(stats.total_keys, 5); // name, version, dependencies, foo, bar
                assert_eq!(stats.string_count, 4); // "test", "1.0", "1.0", "2.0"
            }
            OutlineType::Markdown => panic!("Expected Structured type, got Markdown"),
        }
        // For structured files, items is empty (stats are shown instead)
        assert!(outline.items.is_empty());
    }

    #[test]
    fn test_extract_outline_for_markdown_file() {
        use std::path::Path;

        let markdown = "# Title\n## Section\n### Subsection";

        let outline = extract_outline_for_file(markdown, Some(Path::new("README.md")));

        assert_eq!(outline.outline_type, OutlineType::Markdown);
        assert_eq!(outline.items.len(), 3);
    }

    #[test]
    fn test_extract_outline_no_path_defaults_to_markdown() {
        let content = "# Title\n\nSome text";

        let outline = extract_outline_for_file(content, None);

        assert_eq!(outline.outline_type, OutlineType::Markdown);
    }

    #[test]
    fn test_structured_outline_type() {
        assert_eq!(OutlineType::default(), OutlineType::Markdown);
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Content Type Extraction Tests
    // ─────────────────────────────────────────────────────────────────────────

    #[test]
    fn test_code_block_extraction() {
        let text = "# Title\n\n```rust\nfn main() {}\n```\n\nSome text";
        let outline = extract_outline(text);

        // Should have 2 items: heading and code block
        assert_eq!(outline.items.len(), 2);
        assert_eq!(outline.heading_count, 1);

        // Check heading
        assert!(matches!(
            outline.items[0].content_type,
            ContentType::Heading(1)
        ));

        // Check code block
        assert!(matches!(
            outline.items[1].content_type,
            ContentType::CodeBlock
        ));
        assert_eq!(outline.items[1].line, 3); // Line where code block starts
    }

    #[test]
    fn test_mermaid_diagram_extraction() {
        let text = "# Flowchart\n\n```mermaid\nflowchart TD\n    A --> B\n```";
        let outline = extract_outline(text);

        assert_eq!(outline.items.len(), 2);

        // Check mermaid diagram
        assert!(matches!(
            outline.items[1].content_type,
            ContentType::MermaidDiagram
        ));
        assert!(outline.items[1].title.contains("Mermaid"));
    }

    #[test]
    fn test_table_extraction() {
        let text = "# Data\n\n| Col1 | Col2 |\n|------|------|\n| A    | B    |\n\nText after";
        let outline = extract_outline(text);

        // Should have heading and table
        assert_eq!(outline.items.len(), 2);
        assert!(matches!(outline.items[1].content_type, ContentType::Table));
    }

    #[test]
    fn test_image_extraction() {
        let text = "# Images\n\n![My Image](path/to/image.png)\n\nMore text";
        let outline = extract_outline(text);

        assert_eq!(outline.items.len(), 2);
        assert!(matches!(outline.items[1].content_type, ContentType::Image));
        assert_eq!(outline.items[1].title, "My Image");
    }

    #[test]
    fn test_image_extraction_no_alt_text() {
        let text = "![](path/to/logo.png)";
        let outline = extract_outline(text);

        assert_eq!(outline.items.len(), 1);
        assert!(matches!(outline.items[0].content_type, ContentType::Image));
        assert_eq!(outline.items[0].title, "logo.png"); // Uses filename
    }

    #[test]
    fn test_blockquote_extraction() {
        let text = "# Quote Section\n\n> This is a quote\n> Spanning multiple lines\n\nNormal text";
        let outline = extract_outline(text);

        assert_eq!(outline.items.len(), 2);
        assert!(matches!(
            outline.items[1].content_type,
            ContentType::Blockquote
        ));
    }

    #[test]
    fn test_mixed_content_types() {
        let text = r#"# Document

This is some intro text.

## Code Example

```python
print("Hello")
```

## Diagram

```mermaid
graph TD
    A --> B
```

## Data Table

| Name | Value |
|------|-------|
| foo  | 123   |

## Important Note

> This is a blockquote
> with multiple lines

## Image

![Screenshot](./screenshot.png)

The end."#;

        let outline = extract_outline(text);

        // Count by type
        let headings: Vec<_> = outline
            .items
            .iter()
            .filter(|i| i.content_type.is_heading())
            .collect();
        let code_blocks: Vec<_> = outline
            .items
            .iter()
            .filter(|i| matches!(i.content_type, ContentType::CodeBlock))
            .collect();
        let mermaid: Vec<_> = outline
            .items
            .iter()
            .filter(|i| matches!(i.content_type, ContentType::MermaidDiagram))
            .collect();
        let tables: Vec<_> = outline
            .items
            .iter()
            .filter(|i| matches!(i.content_type, ContentType::Table))
            .collect();
        let blockquotes: Vec<_> = outline
            .items
            .iter()
            .filter(|i| matches!(i.content_type, ContentType::Blockquote))
            .collect();
        let images: Vec<_> = outline
            .items
            .iter()
            .filter(|i| matches!(i.content_type, ContentType::Image))
            .collect();

        assert_eq!(headings.len(), 6, "Should have 6 headings");
        assert_eq!(code_blocks.len(), 1, "Should have 1 code block");
        assert_eq!(mermaid.len(), 1, "Should have 1 mermaid diagram");
        assert_eq!(tables.len(), 1, "Should have 1 table");
        assert_eq!(blockquotes.len(), 1, "Should have 1 blockquote");
        assert_eq!(images.len(), 1, "Should have 1 image");

        // Verify heading_count only counts headings
        assert_eq!(outline.heading_count, 6);
    }

    #[test]
    fn test_content_inside_code_block_ignored() {
        // Content inside code blocks should NOT be extracted
        let text = r#"```markdown
# This is not a heading
| not | a | table |
> not a quote
![not an image](url)
```"#;

        let outline = extract_outline(text);

        // Should only have the code block itself, nothing inside it
        assert_eq!(outline.items.len(), 1);
        assert!(matches!(
            outline.items[0].content_type,
            ContentType::CodeBlock
        ));
    }

    #[test]
    fn test_content_type_label() {
        assert_eq!(ContentType::Heading(1).label(), "H1");
        assert_eq!(ContentType::Heading(2).label(), "H2");
        assert_eq!(ContentType::CodeBlock.label(), "</>");
        assert_eq!(ContentType::MermaidDiagram.label(), "◇");
        assert_eq!(ContentType::Table.label(), "⊞");
        assert_eq!(ContentType::Image.label(), "▣");
        assert_eq!(ContentType::Blockquote.label(), "❝");
    }

    #[test]
    fn test_content_type_heading_level() {
        assert_eq!(ContentType::Heading(1).heading_level(), Some(1));
        assert_eq!(ContentType::Heading(3).heading_level(), Some(3));
        assert_eq!(ContentType::CodeBlock.heading_level(), None);
        assert_eq!(ContentType::Table.heading_level(), None);
    }

    #[test]
    fn test_content_type_is_heading() {
        assert!(ContentType::Heading(1).is_heading());
        assert!(ContentType::Heading(6).is_heading());
        assert!(!ContentType::CodeBlock.is_heading());
        assert!(!ContentType::MermaidDiagram.is_heading());
        assert!(!ContentType::Table.is_heading());
        assert!(!ContentType::Image.is_heading());
        assert!(!ContentType::Blockquote.is_heading());
    }

    #[test]
    fn test_is_table_line() {
        // Valid table lines
        assert!(is_table_line("| A | B |"));
        assert!(is_table_line("|---|---|"));
        assert!(is_table_line("| cell |  |"));

        // Not table lines
        assert!(!is_table_line("regular text"));
        assert!(!is_table_line("> quote | with pipe")); // Blockquote takes precedence
        assert!(!is_table_line("# Heading"));
    }

    #[test]
    fn test_parse_image() {
        // With alt text
        assert_eq!(
            parse_image("![alt text](url.png)"),
            Some("alt text".to_string())
        );

        // Without alt text - uses filename
        assert_eq!(
            parse_image("![](path/to/image.png)"),
            Some("image.png".to_string())
        );

        // Not an image
        assert_eq!(parse_image("regular text"), None);
        assert_eq!(parse_image("[link](url)"), None); // Link, not image
    }

    #[test]
    fn buffer_outline_matches_string_outline() {
        let text = "# Heading\n\n```mermaid\ngraph TD\n  A-->B\n```\n\n![alt](pic.png)\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n> quote\n> more\n";
        let from_str = extract_outline(text);
        let buffer = crate::editor::TextBuffer::from_string(text);
        let from_buf = extract_outline_from_buffer(&buffer);
        assert_eq!(from_str.heading_count, from_buf.heading_count);
        assert_eq!(from_str.estimated_read_time, from_buf.estimated_read_time);
        assert_eq!(from_str.items.len(), from_buf.items.len());
        for (a, b) in from_str.items.iter().zip(&from_buf.items) {
            assert_eq!(a.level, b.level);
            assert_eq!(a.title, b.title);
            assert_eq!(a.line, b.line);
            assert_eq!(a.char_offset, b.char_offset);
            assert_eq!(a.content_type, b.content_type);
        }
    }

    #[test]
    fn test_extract_outline_for_jsonc_file() {
        let jsonc = "// header\n{\"model\": \"claude\", \"nested\": {\"a\": 1,},}\n";
        let outline = extract_outline_for_file(jsonc, Some(Path::new("opencode.jsonc")));
        match outline.outline_type {
            OutlineType::Structured(stats) => {
                assert!(stats.parse_success, "JSONC outline parse should succeed");
            }
            other => panic!("expected Structured outline for .jsonc, got {:?}", other),
        }
    }
}
