//! Fold detection algorithms for code folding.
//!
//! This module implements fold region detection for different content types:
//! - Markdown headings, code blocks, and lists
//! - Indentation-based folding for JSON/YAML

use super::TextBuffer;
use crate::state::{FileType, FoldKind, FoldRegion, FoldState};

trait LineSource {
    fn len(&self) -> usize;
    fn with_line<R>(&self, index: usize, f: impl FnOnce(&str) -> R) -> R;
}

struct StrLines<'a>(&'a [&'a str]);

impl LineSource for StrLines<'_> {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn with_line<R>(&self, index: usize, f: impl FnOnce(&str) -> R) -> R {
        f(self.0.get(index).copied().unwrap_or(""))
    }
}

struct BufferLines<'a>(&'a TextBuffer);

impl LineSource for BufferLines<'_> {
    fn len(&self) -> usize {
        self.0.logical_line_count()
    }

    fn with_line<R>(&self, index: usize, f: impl FnOnce(&str) -> R) -> R {
        self.0.with_logical_line(index, f)
    }
}

/// Detect all foldable regions in a document.
///
/// This function analyzes the document content and returns fold regions
/// based on the file type and enabled fold kinds.
///
/// Files under the large-file threshold keep this `&str` path. Larger files
/// use [`detect_fold_regions_from_buffer`] so the scan does not allocate a
/// document `String`.
pub fn detect_fold_regions(
    content: &str,
    file_type: FileType,
    fold_headings: bool,
    fold_code_blocks: bool,
    fold_lists: bool,
    fold_indentation: bool,
) -> FoldState {
    let lines: Vec<&str> = content.lines().collect();
    detect_from_lines(
        &StrLines(&lines),
        file_type,
        fold_headings,
        fold_code_blocks,
        fold_lists,
        fold_indentation,
    )
}

/// Fold detection that reads rope lines one at a time.
///
/// Does not call [`TextBuffer::materialize_full_string`] and does not collect
/// a `Vec<&str>` that would keep a document string alive.
pub fn detect_fold_regions_from_buffer(
    buffer: &TextBuffer,
    file_type: FileType,
    fold_headings: bool,
    fold_code_blocks: bool,
    fold_lists: bool,
    fold_indentation: bool,
) -> FoldState {
    detect_from_lines(
        &BufferLines(buffer),
        file_type,
        fold_headings,
        fold_code_blocks,
        fold_lists,
        fold_indentation,
    )
}

fn detect_from_lines<L: LineSource>(
    lines: &L,
    file_type: FileType,
    fold_headings: bool,
    fold_code_blocks: bool,
    fold_lists: bool,
    fold_indentation: bool,
) -> FoldState {
    let mut fold_state = FoldState::new();

    if lines.len() == 0 {
        fold_state.mark_clean();
        return fold_state;
    }

    match file_type {
        FileType::Markdown => {
            if fold_headings {
                detect_markdown_headings(lines, &mut fold_state);
            }
            if fold_code_blocks {
                detect_markdown_code_blocks(lines, &mut fold_state);
            }
            if fold_lists {
                detect_markdown_lists(lines, &mut fold_state);
            }
        }
        FileType::Json | FileType::Yaml | FileType::Toml => {
            if fold_indentation {
                detect_indentation_folds(lines, &mut fold_state);
            }
        }
        FileType::Csv | FileType::Tsv | FileType::Image | FileType::Pdf => {}
        FileType::Unknown => {
            if fold_indentation {
                detect_indentation_folds(lines, &mut fold_state);
            }
        }
    }

    fold_state.mark_clean();
    fold_state
}

// ─────────────────────────────────────────────────────────────────────────────
// Markdown Folding
// ─────────────────────────────────────────────────────────────────────────────

/// Detect markdown heading levels (ATX style: #, ##, ###, etc.)
fn get_heading_level(line: &str) -> Option<u8> {
    let trimmed = line.trim_start();
    if !trimmed.starts_with('#') {
        return None;
    }

    let hash_count = trimmed.chars().take_while(|&c| c == '#').count();
    if hash_count > 6 {
        return None;
    }

    // Must have space after hashes or be just hashes (for some parsers)
    let after_hashes = &trimmed[hash_count..];
    if after_hashes.is_empty() || after_hashes.starts_with(' ') {
        return Some(hash_count as u8);
    }

    None
}

/// Detect markdown headings and their content as fold regions.
///
/// A heading fold region starts at the heading line and ends at:
/// - The line before the next heading of same or higher level
/// - Or the end of the document
fn detect_markdown_headings<L: LineSource>(lines: &L, fold_state: &mut FoldState) {
    let mut headings: Vec<(usize, u8, String)> = Vec::new();

    // First pass: find all headings
    for line_num in 0..lines.len() {
        lines.with_line(line_num, |line| {
            if let Some(level) = get_heading_level(line) {
                // Extract heading text for preview
                let raw_title = line.trim_start_matches('#').trim();
                let text = crate::markdown::strip_github_inline_html_plain(raw_title)
                    .chars()
                    .take(50)
                    .collect::<String>();
                headings.push((line_num, level, text));
            }
        });
    }

    // Second pass: determine fold regions for each heading
    for (i, (start_line, level, preview_text)) in headings.iter().enumerate() {
        // Find the end of this heading's content
        let end_line = if i + 1 < headings.len() {
            // Look for the next heading of same or higher (lower number) level
            let mut found_end = None;
            for j in (i + 1)..headings.len() {
                let (next_line, next_level, _) = &headings[j];
                if *next_level <= *level {
                    // Found a heading of same or higher level
                    found_end = Some(next_line.saturating_sub(1));
                    break;
                }
            }
            // If no same/higher level heading found, fold until next heading
            found_end.unwrap_or_else(|| {
                if i + 1 < headings.len() {
                    headings[i + 1].0.saturating_sub(1)
                } else {
                    lines.len().saturating_sub(1)
                }
            })
        } else {
            // Last heading - fold until end of document
            lines.len().saturating_sub(1)
        };

        // Only create fold if there's content to fold (more than just the heading line)
        if end_line > *start_line {
            // Skip trailing empty lines
            let mut actual_end = end_line;
            while actual_end > *start_line && lines.with_line(actual_end, |l| l.trim().is_empty()) {
                actual_end -= 1;
            }

            if actual_end > *start_line {
                let region = FoldRegion::with_preview(
                    fold_state.next_id(),
                    *start_line,
                    actual_end,
                    FoldKind::Heading(*level),
                    preview_text.clone(),
                );
                fold_state.add_region(region);
            }
        }
    }
}

/// Check if a line is a fenced code block delimiter (``` or ~~~)
fn is_code_fence(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    if trimmed.starts_with("```") {
        Some("```")
    } else if trimmed.starts_with("~~~") {
        Some("~~~")
    } else {
        None
    }
}

/// Detect fenced code blocks as fold regions.
fn detect_markdown_code_blocks<L: LineSource>(lines: &L, fold_state: &mut FoldState) {
    let mut in_fence = false;
    let mut fence_char: &'static str = "";
    let mut start_line = 0;
    let mut preview_text = String::new();

    for line_num in 0..lines.len() {
        lines.with_line(line_num, |line| {
            if let Some(fence) = is_code_fence(line) {
                // `is_code_fence` returns a static marker, not a slice of `line`.
                let marker: &'static str = if fence.starts_with('`') { "```" } else { "~~~" };
                if !in_fence {
                    in_fence = true;
                    fence_char = marker;
                    start_line = line_num;
                    let after_fence = line.trim_start().trim_start_matches(marker).trim();
                    preview_text = if after_fence.is_empty() {
                        "code".to_string()
                    } else {
                        after_fence.chars().take(20).collect()
                    };
                } else if line.trim_start().starts_with(fence_char) {
                    in_fence = false;

                    if line_num > start_line {
                        let region = FoldRegion::with_preview(
                            fold_state.next_id(),
                            start_line,
                            line_num,
                            FoldKind::CodeBlock,
                            format!("```{}", preview_text),
                        );
                        fold_state.add_region(region);
                    }
                }
            }
        });
    }
}

/// Get the indentation level of a list item (counting leading spaces/tabs).
fn get_list_indent(line: &str) -> Option<usize> {
    let trimmed = line.trim_start();

    // Check for unordered list markers: -, *, +
    if trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ") {
        return Some(line.len() - trimmed.len());
    }

    // Check for ordered list markers: 1. 2. etc.
    let mut chars = trimmed.chars().peekable();
    let mut has_digit = false;
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() {
            has_digit = true;
            chars.next();
        } else {
            break;
        }
    }

    if has_digit {
        if let Some('.') = chars.next() {
            if let Some(' ') = chars.next() {
                return Some(line.len() - trimmed.len());
            }
        }
    }

    None
}

/// Detect nested list hierarchies as fold regions.
fn detect_markdown_lists<L: LineSource>(lines: &L, fold_state: &mut FoldState) {
    for line_num in 0..lines.len() {
        let Some(indent) = lines.with_line(line_num, get_list_indent) else {
            continue;
        };
        let preview = lines.with_line(line_num, |line| {
            line.trim().chars().take(40).collect::<String>()
        });

        let mut end_line = line_num;
        let mut has_nested = false;

        for future_idx in (line_num + 1)..lines.len() {
            let action = lines.with_line(future_idx, |future_line| {
                let future_trimmed = future_line.trim();
                if future_trimmed.is_empty() {
                    return ListLook::Skip;
                }
                let future_indent = future_line.len() - future_trimmed.len();
                if let Some(nested_indent) = get_list_indent(future_line) {
                    if nested_indent > indent {
                        ListLook::Nested
                    } else {
                        ListLook::Stop
                    }
                } else if future_indent > indent {
                    ListLook::Nested
                } else {
                    ListLook::Stop
                }
            });
            match action {
                ListLook::Skip => {}
                ListLook::Nested => {
                    has_nested = true;
                    end_line = future_idx;
                }
                ListLook::Stop => break,
            }
        }

        if has_nested && end_line > line_num {
            let region = FoldRegion::with_preview(
                fold_state.next_id(),
                line_num,
                end_line,
                FoldKind::List,
                preview,
            );
            fold_state.add_region(region);
        }
    }
}

enum ListLook {
    Skip,
    Nested,
    Stop,
}

// ─────────────────────────────────────────────────────────────────────────────
// Indentation-Based Folding (JSON/YAML/TOML)
// ─────────────────────────────────────────────────────────────────────────────

/// Get the indentation level of a line (number of leading spaces).
fn get_indentation(line: &str) -> usize {
    line.chars().take_while(|&c| c == ' ' || c == '\t').count()
}

/// Detect indentation-based fold regions.
///
/// Creates fold regions for lines that have more-indented content following them.
fn detect_indentation_folds<L: LineSource>(lines: &L, fold_state: &mut FoldState) {
    let mut i = 0;

    while i < lines.len() {
        let (is_empty, current_indent, preview) = lines.with_line(i, |line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                (true, 0, String::new())
            } else {
                (
                    false,
                    get_indentation(line),
                    trimmed.chars().take(50).collect::<String>(),
                )
            }
        });

        if is_empty {
            i += 1;
            continue;
        }

        let mut end_line = i;
        let mut found_nested = false;

        for j in (i + 1)..lines.len() {
            let action = lines.with_line(j, |future_line| {
                let future_trimmed = future_line.trim();
                if future_trimmed.is_empty() {
                    return ListLook::Skip;
                }
                if get_indentation(future_line) > current_indent {
                    ListLook::Nested
                } else {
                    ListLook::Stop
                }
            });
            match action {
                ListLook::Skip => {}
                ListLook::Nested => {
                    found_nested = true;
                    end_line = j;
                }
                ListLook::Stop => break,
            }
        }

        if found_nested && end_line > i {
            let region = FoldRegion::with_preview(
                fold_state.next_id(),
                i,
                end_line,
                FoldKind::Indentation,
                preview,
            );
            fold_state.add_region(region);
        }

        i += 1;
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heading_level_detection() {
        assert_eq!(get_heading_level("# Heading 1"), Some(1));
        assert_eq!(get_heading_level("## Heading 2"), Some(2));
        assert_eq!(get_heading_level("### Heading 3"), Some(3));
        assert_eq!(get_heading_level("###### Heading 6"), Some(6));
        assert_eq!(get_heading_level("####### Too many"), None);
        assert_eq!(get_heading_level("Not a heading"), None);
        assert_eq!(get_heading_level("#NoSpace"), None);
        assert_eq!(get_heading_level("  ## Indented heading"), Some(2));
    }

    #[test]
    fn test_code_fence_detection() {
        assert_eq!(is_code_fence("```rust"), Some("```"));
        assert_eq!(is_code_fence("~~~python"), Some("~~~"));
        assert_eq!(is_code_fence("```"), Some("```"));
        assert_eq!(is_code_fence("  ```"), Some("```"));
        assert_eq!(is_code_fence("not a fence"), None);
    }

    #[test]
    fn test_list_indent_detection() {
        assert_eq!(get_list_indent("- Item"), Some(0));
        assert_eq!(get_list_indent("  - Nested"), Some(2));
        assert_eq!(get_list_indent("* Asterisk"), Some(0));
        assert_eq!(get_list_indent("1. Numbered"), Some(0));
        assert_eq!(get_list_indent("  10. Nested numbered"), Some(2));
        assert_eq!(get_list_indent("Not a list"), None);
    }

    #[test]
    fn test_markdown_heading_folds() {
        let content = "# Title\n\nSome content\n\n## Section\n\nMore content\n\n# Another";
        let fold_state =
            detect_fold_regions(content, FileType::Markdown, true, false, false, false);

        // Should have folds for "Title" section (lines 0-3) and "Section" (lines 4-6)
        assert!(!fold_state.is_empty());

        let regions = fold_state.regions();
        // Check that we have heading folds
        assert!(regions
            .iter()
            .any(|r| matches!(r.kind, FoldKind::Heading(_))));
    }

    #[test]
    fn test_code_block_folds() {
        let content = "Text\n\n```rust\nfn main() {}\n```\n\nMore text";
        let fold_state =
            detect_fold_regions(content, FileType::Markdown, false, true, false, false);

        let regions = fold_state.regions();
        assert_eq!(regions.len(), 1);
        assert!(matches!(regions[0].kind, FoldKind::CodeBlock));
        assert_eq!(regions[0].start_line, 2);
        assert_eq!(regions[0].end_line, 4);
    }

    #[test]
    fn test_indentation_folds_json() {
        let content = "{\n  \"key\": {\n    \"nested\": true\n  }\n}";
        let fold_state = detect_fold_regions(content, FileType::Json, false, false, false, true);

        assert!(!fold_state.is_empty());
        let regions = fold_state.regions();
        assert!(regions
            .iter()
            .any(|r| matches!(r.kind, FoldKind::Indentation)));
    }

    #[test]
    fn rope_folds_match_str_lines() {
        let content = "# Title\n\nSome content\n\n## Section\n\n- item\n  - nested\n\n```rust\nlet x = 1;\n```\n";
        let from_str = detect_fold_regions(content, FileType::Markdown, true, true, true, true);
        let buffer = crate::editor::TextBuffer::from_string(content);
        let from_rope =
            detect_fold_regions_from_buffer(&buffer, FileType::Markdown, true, true, true, true);
        let project = |state: &FoldState| {
            state
                .regions()
                .iter()
                .map(|r| (r.start_line, r.end_line, r.kind, r.preview_text.clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(project(&from_str), project(&from_rope));
    }
}
