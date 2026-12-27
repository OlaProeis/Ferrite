//! File tree data structures and directory scanning.
//!
//! Supports lazy loading: directories are scanned on-demand when expanded,
//! not all at once when opening a workspace. This prevents UI freezes on
//! large directory trees.

// Allow dead code - includes tree traversal methods and statistics for future
// file tree features like search, bulk operations, and state restoration
// - manual_strip: Pattern matching for glob patterns is clearer with explicit slicing
#![allow(dead_code)]
#![allow(clippy::manual_strip)]

use std::path::{Path, PathBuf};

// ─────────────────────────────────────────────────────────────────────────────
// File Tree Node
// ─────────────────────────────────────────────────────────────────────────────

/// A node in the file tree representing a file or directory.
#[derive(Debug, Clone)]
pub struct FileTreeNode {
    /// Display name of the file or folder
    pub name: String,

    /// Full path to this item
    pub path: PathBuf,

    /// Type of node (file or directory with children)
    pub kind: FileTreeNodeKind,

    /// Whether this node is expanded in the UI (for directories)
    pub is_expanded: bool,
}

/// The kind of file tree node.
#[derive(Debug, Clone)]
pub enum FileTreeNodeKind {
    /// A regular file
    File,

    /// A directory that hasn't been scanned yet (lazy loading)
    DirectoryNotLoaded,

    /// A directory with children (has been scanned)
    Directory {
        /// Child nodes (files and subdirectories)
        children: Vec<FileTreeNode>,
    },
}

impl FileTreeNode {
    /// Create a new file node.
    pub fn file(name: String, path: PathBuf) -> Self {
        Self {
            name,
            path,
            kind: FileTreeNodeKind::File,
            is_expanded: false,
        }
    }

    /// Create a new directory node with children (already loaded).
    pub fn directory(name: String, path: PathBuf, children: Vec<FileTreeNode>) -> Self {
        Self {
            name,
            path,
            kind: FileTreeNodeKind::Directory { children },
            is_expanded: false,
        }
    }

    /// Create a new directory node that hasn't been scanned yet (lazy loading).
    pub fn directory_not_loaded(name: String, path: PathBuf) -> Self {
        Self {
            name,
            path,
            kind: FileTreeNodeKind::DirectoryNotLoaded,
            is_expanded: false,
        }
    }

    /// Check if this node is a directory (loaded or not).
    pub fn is_directory(&self) -> bool {
        matches!(
            self.kind,
            FileTreeNodeKind::Directory { .. } | FileTreeNodeKind::DirectoryNotLoaded
        )
    }

    /// Check if this directory needs to be loaded (lazy loading).
    pub fn needs_loading(&self) -> bool {
        matches!(self.kind, FileTreeNodeKind::DirectoryNotLoaded)
    }

    /// Check if this node is a file.
    pub fn is_file(&self) -> bool {
        matches!(self.kind, FileTreeNodeKind::File)
    }

    /// Get children if this is a loaded directory.
    pub fn children(&self) -> Option<&[FileTreeNode]> {
        match &self.kind {
            FileTreeNodeKind::Directory { children } => Some(children),
            FileTreeNodeKind::DirectoryNotLoaded | FileTreeNodeKind::File => None,
        }
    }

    /// Get mutable children if this is a loaded directory.
    pub fn children_mut(&mut self) -> Option<&mut Vec<FileTreeNode>> {
        match &mut self.kind {
            FileTreeNodeKind::Directory { children } => Some(children),
            FileTreeNodeKind::DirectoryNotLoaded | FileTreeNodeKind::File => None,
        }
    }

    /// Toggle the expanded state of this node.
    pub fn toggle_expanded(&mut self) {
        self.is_expanded = !self.is_expanded;
    }

    /// Set expanded state for a node at the given path.
    pub fn set_expanded(&mut self, target_path: &Path, expanded: bool) -> bool {
        if self.path == target_path {
            self.is_expanded = expanded;
            return true;
        }

        if let FileTreeNodeKind::Directory { children } = &mut self.kind {
            for child in children {
                if child.set_expanded(target_path, expanded) {
                    return true;
                }
            }
        }
        false
    }

    /// Get all expanded paths in this tree (for persistence).
    pub fn get_expanded_paths(&self) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        self.collect_expanded_paths(&mut paths);
        paths
    }

    fn collect_expanded_paths(&self, paths: &mut Vec<PathBuf>) {
        if self.is_expanded {
            paths.push(self.path.clone());
        }
        if let FileTreeNodeKind::Directory { children } = &self.kind {
            for child in children {
                child.collect_expanded_paths(paths);
            }
        }
    }

    /// Restore expanded state from a list of paths.
    pub fn restore_expanded_paths(&mut self, expanded_paths: &[PathBuf]) {
        self.is_expanded = expanded_paths.contains(&self.path);
        if let FileTreeNodeKind::Directory { children } = &mut self.kind {
            for child in children {
                child.restore_expanded_paths(expanded_paths);
            }
        }
    }

    /// Find a node by path.
    pub fn find(&self, target_path: &Path) -> Option<&FileTreeNode> {
        if self.path == target_path {
            return Some(self);
        }

        if let FileTreeNodeKind::Directory { children } = &self.kind {
            for child in children {
                if let Some(found) = child.find(target_path) {
                    return Some(found);
                }
            }
        }
        None
    }

    /// Find a mutable node by path.
    pub fn find_mut(&mut self, target_path: &Path) -> Option<&mut FileTreeNode> {
        if self.path == target_path {
            return Some(self);
        }

        if let FileTreeNodeKind::Directory { children } = &mut self.kind {
            for child in children {
                if let Some(found) = child.find_mut(target_path) {
                    return Some(found);
                }
            }
        }
        None
    }

    /// Load children for this directory if not already loaded.
    ///
    /// Returns true only after a successful scan. A failed scan can be retried.
    pub fn load_children(&mut self, hidden_patterns: &[String]) -> bool {
        if !matches!(self.kind, FileTreeNodeKind::DirectoryNotLoaded) {
            return false;
        }

        let Ok(children) = scan_children_shallow(&self.path, hidden_patterns) else {
            return false;
        };
        self.kind = FileTreeNodeKind::Directory { children };
        true
    }

    /// Load only the target's ancestors and expand them if the file is in the tree.
    pub fn reveal_file(&mut self, target: &Path, hidden_patterns: &[String]) -> bool {
        self.load_file_path(target, hidden_patterns, true)
    }

    /// A refresh can check for a missing row without opening folders in a background window.
    pub(crate) fn load_file_path(
        &mut self,
        target: &Path,
        hidden_patterns: &[String],
        expand: bool,
    ) -> bool {
        if self.path == target {
            return self.is_file();
        }
        if !target.starts_with(&self.path) {
            return false;
        }

        self.load_children(hidden_patterns);
        let Some(child) = self.children_mut().and_then(|children| {
            children
                .iter_mut()
                .find(|node| target.starts_with(&node.path))
        }) else {
            return false;
        };

        // A missing or filtered file must not open a partially matched branch.
        let found = child.load_file_path(target, hidden_patterns, expand);
        if found && expand {
            self.is_expanded = true;
        }
        found
    }

    /// Get the file extension (lowercase) for this node.
    pub fn extension(&self) -> Option<String> {
        self.path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_lowercase())
    }

    /// Get an icon character based on the file type.
    pub fn icon(&self) -> &'static str {
        match &self.kind {
            FileTreeNodeKind::Directory { .. } | FileTreeNodeKind::DirectoryNotLoaded => {
                crate::ui::phosphor_icons::folder_icon(self.is_expanded)
            }
            FileTreeNodeKind::File => {
                crate::ui::phosphor_icons::file_icon_for_extension(self.extension().as_deref())
            }
        }
    }

    /// Count all files in this tree (recursive, only counts loaded directories).
    pub fn file_count(&self) -> usize {
        match &self.kind {
            FileTreeNodeKind::File => 1,
            FileTreeNodeKind::DirectoryNotLoaded => 0, // Unknown, not loaded
            FileTreeNodeKind::Directory { children } => {
                children.iter().map(|c| c.file_count()).sum()
            }
        }
    }

    /// Count all directories in this tree (recursive, only counts loaded directories).
    pub fn directory_count(&self) -> usize {
        match &self.kind {
            FileTreeNodeKind::File => 0,
            FileTreeNodeKind::DirectoryNotLoaded => 1, // Count self even if not loaded
            FileTreeNodeKind::Directory { children } => {
                1 + children.iter().map(|c| c.directory_count()).sum::<usize>()
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Directory Scanning
// ─────────────────────────────────────────────────────────────────────────────

/// Scan a directory and build a file tree (full recursive scan).
///
/// **WARNING**: This scans the entire tree recursively and can be slow for large
/// directories. Consider using `scan_directory_shallow()` for better performance.
///
/// Hidden patterns are glob-like patterns for files/folders to ignore.
/// Default patterns like .git, node_modules, target are always excluded.
pub fn scan_directory(root: &Path, hidden_patterns: &[String]) -> FileTreeNode {
    let name = root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("workspace")
        .to_string();

    let children = scan_children_recursive(root, hidden_patterns);

    let mut node = FileTreeNode::directory(name, root.to_path_buf(), children);
    node.is_expanded = true; // Root is always expanded
    node
}

/// Scan a directory shallowly - only the root and first level of children.
///
/// Subdirectories are marked as `DirectoryNotLoaded` and will be scanned
/// lazily when expanded. This is much faster for large directory trees.
///
/// Hidden patterns are glob-like patterns for files/folders to ignore.
pub fn scan_directory_shallow(root: &Path, hidden_patterns: &[String]) -> FileTreeNode {
    let name = root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("workspace")
        .to_string();

    let mut node = FileTreeNode::directory_not_loaded(name, root.to_path_buf());
    node.is_expanded = node.load_children(hidden_patterns);
    node
}

/// Scan children of a directory recursively (full scan).
fn scan_children_recursive(dir: &Path, hidden_patterns: &[String]) -> Vec<FileTreeNode> {
    let mut entries: Vec<FileTreeNode> = Vec::new();

    // Read directory entries
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return entries;
    };

    for entry in read_dir.flatten() {
        let path = entry.path();
        let name = match entry.file_name().into_string() {
            Ok(n) => n,
            Err(_) => continue, // Skip entries with invalid UTF-8 names
        };

        // Skip hidden files (starting with .)
        if name.starts_with('.') && !is_allowed_dot_file(&name) {
            continue;
        }

        // Skip files matching hidden patterns
        if should_hide(&name, hidden_patterns) {
            continue;
        }

        let node = if path.is_dir() {
            let children = scan_children_recursive(&path, hidden_patterns);
            FileTreeNode::directory(name, path, children)
        } else {
            FileTreeNode::file(name, path)
        };

        entries.push(node);
    }

    sort_entries(&mut entries);
    entries
}

/// Scan children of a directory shallowly (no recursion).
///
/// Subdirectories are marked as `DirectoryNotLoaded` for lazy loading.
fn scan_children_shallow(
    dir: &Path,
    hidden_patterns: &[String],
) -> std::io::Result<Vec<FileTreeNode>> {
    let mut entries: Vec<FileTreeNode> = Vec::new();

    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = match entry.file_name().into_string() {
            Ok(n) => n,
            Err(_) => continue, // Skip entries with invalid UTF-8 names
        };

        // Skip hidden files (starting with .)
        if name.starts_with('.') && !is_allowed_dot_file(&name) {
            continue;
        }

        // Skip files matching hidden patterns
        if should_hide(&name, hidden_patterns) {
            continue;
        }

        let node = if path.is_dir() {
            // Mark as not loaded - will be scanned when expanded
            FileTreeNode::directory_not_loaded(name, path)
        } else {
            FileTreeNode::file(name, path)
        };

        entries.push(node);
    }

    sort_entries(&mut entries);
    Ok(entries)
}

/// Sort file tree entries: directories first, then alphabetically (case-insensitive).
fn sort_entries(entries: &mut Vec<FileTreeNode>) {
    entries.sort_by(|a, b| match (a.is_directory(), b.is_directory()) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
    });
}

/// Whether a directory entry should be skipped during a full workspace walk.
///
/// Matches lazy file-tree rules: hidden dot entries (except allowlisted names) and
/// configured hidden folder/file patterns.
pub(crate) fn entry_hidden(name: &str, hidden_patterns: &[String]) -> bool {
    if name.starts_with('.') && !is_allowed_dot_file(name) {
        return true;
    }
    should_hide(name, hidden_patterns)
}

/// Check if a dot file should be shown (some are important).
fn is_allowed_dot_file(name: &str) -> bool {
    matches!(
        name,
        ".gitignore" | ".env" | ".env.example" | ".editorconfig" | ".prettierrc" | ".eslintrc"
    )
}

/// Check if a file/folder should be hidden based on patterns.
fn should_hide(name: &str, patterns: &[String]) -> bool {
    for pattern in patterns {
        // Simple pattern matching: exact match or glob-like
        if pattern == name {
            return true;
        }
        // Simple wildcard: *.ext
        if let Some(suffix) = pattern.strip_prefix('*') {
            if name.ends_with(suffix) {
                return true;
            }
        }
    }
    false
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveal_file_loads_only_matching_ancestors() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let folder = root.join("my notes");
        let nested = folder.join("drafts");
        let file = nested.join("日本語.md");
        let sibling = root.join("my");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::create_dir(&sibling).unwrap();
        std::fs::write(&file, "").unwrap();
        std::fs::write(nested.join("hidden.log"), "").unwrap();
        let patterns = ["*.log".to_string()];
        let mut tree = scan_directory_shallow(root, &patterns);
        tree.is_expanded = false;

        assert!(!tree.reveal_file(&nested.join("hidden.log"), &patterns));
        assert!(!tree.reveal_file(&nested.join("missing.md"), &patterns));
        assert!(!tree.reveal_file(&nested, &patterns));
        assert!(tree.get_expanded_paths().is_empty());

        assert!(tree.reveal_file(&file, &patterns));
        assert_eq!(
            tree.get_expanded_paths(),
            [root.to_path_buf(), folder, nested]
        );
        assert!(tree.find(&sibling).unwrap().needs_loading());
    }

    #[test]
    fn failed_reveal_keeps_directory_retryable_but_caches_empty_scans() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("notes");
        std::fs::create_dir(&folder).unwrap();
        let mut tree = scan_directory_shallow(dir.path(), &[]);

        // Simulate an unavailable directory without relying on OS permissions.
        std::fs::remove_dir(&folder).unwrap();
        assert!(!tree.reveal_file(&folder.join("draft.md"), &[]));
        let node = tree.find_mut(&folder).unwrap();
        assert!(node.needs_loading());
        assert!(!node.is_expanded);

        std::fs::create_dir(&folder).unwrap();
        assert!(node.load_children(&[]));
        assert!(node.children().unwrap().is_empty());
        assert!(!node.load_children(&[]));
    }

    #[test]
    fn test_file_tree_node_file() {
        let node = FileTreeNode::file("test.md".to_string(), PathBuf::from("/test.md"));
        assert!(node.is_file());
        assert!(!node.is_directory());
        assert!(node.children().is_none());
        assert_eq!(node.extension(), Some("md".to_string()));
    }

    #[test]
    fn test_file_tree_node_directory() {
        let children = vec![
            FileTreeNode::file("a.txt".to_string(), PathBuf::from("/dir/a.txt")),
            FileTreeNode::file("b.txt".to_string(), PathBuf::from("/dir/b.txt")),
        ];
        let node = FileTreeNode::directory("dir".to_string(), PathBuf::from("/dir"), children);

        assert!(!node.is_file());
        assert!(node.is_directory());
        assert_eq!(node.children().unwrap().len(), 2);
    }

    #[test]
    fn test_file_tree_node_icons() {
        let md = FileTreeNode::file("test.md".to_string(), PathBuf::from("/test.md"));
        assert_eq!(md.icon(), crate::ui::phosphor_icons::FILE_MD);

        let rs = FileTreeNode::file("main.rs".to_string(), PathBuf::from("/main.rs"));
        assert_eq!(rs.icon(), crate::ui::phosphor_icons::FILE_RS);

        let dir = FileTreeNode::directory("src".to_string(), PathBuf::from("/src"), vec![]);
        assert_eq!(dir.icon(), crate::ui::phosphor_icons::FOLDER);
    }

    #[test]
    fn test_expanded_paths() {
        let mut child =
            FileTreeNode::directory("child".to_string(), PathBuf::from("/root/child"), vec![]);
        child.is_expanded = true;

        let mut root =
            FileTreeNode::directory("root".to_string(), PathBuf::from("/root"), vec![child]);
        root.is_expanded = true;

        let paths = root.get_expanded_paths();
        assert_eq!(paths.len(), 2);
        assert!(paths.contains(&PathBuf::from("/root")));
        assert!(paths.contains(&PathBuf::from("/root/child")));
    }

    #[test]
    fn test_should_hide() {
        let patterns = vec!["node_modules".to_string(), "*.log".to_string()];

        assert!(should_hide("node_modules", &patterns));
        assert!(should_hide("debug.log", &patterns));
        assert!(!should_hide("src", &patterns));
        assert!(!should_hide("main.rs", &patterns));
    }

    #[test]
    fn test_file_count() {
        let tree = FileTreeNode::directory(
            "root".to_string(),
            PathBuf::from("/root"),
            vec![
                FileTreeNode::file("a.txt".to_string(), PathBuf::from("/root/a.txt")),
                FileTreeNode::directory(
                    "sub".to_string(),
                    PathBuf::from("/root/sub"),
                    vec![
                        FileTreeNode::file("b.txt".to_string(), PathBuf::from("/root/sub/b.txt")),
                        FileTreeNode::file("c.txt".to_string(), PathBuf::from("/root/sub/c.txt")),
                    ],
                ),
            ],
        );

        assert_eq!(tree.file_count(), 3);
        assert_eq!(tree.directory_count(), 2); // root + sub
    }
}
