//! Crash-safe document saves (#207).
//!
//! A save used to be `std::fs::write(path, bytes)`, which truncates the document
//! before the new bytes are on disk: a failed or interrupted write (disk full, I/O
//! error, power loss) left the file empty or partial. [`write_replace`] writes the
//! new bytes to a temporary file in the same directory, flushes it, and only then
//! renames it over the document, so the old version stays intact until the new one
//! is complete.

use log::warn;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// File-name prefix of the temporary file a save writes before replacing the document.
const SAVE_TEMP_PREFIX: &str = ".ferrite-save-";
/// File-name suffix of that temporary file.
const SAVE_TEMP_SUFFIX: &str = ".tmp";
/// Longest part of the document name kept in the temporary file name.
const MAX_NAME_IN_TEMP: usize = 48;

/// Whether `path` is a temporary file written by [`write_replace`].
///
/// The file watcher ignores these, so a save does not refresh the workspace tree.
pub fn is_save_temp_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(SAVE_TEMP_PREFIX) && name.ends_with(SAVE_TEMP_SUFFIX))
}

/// Replace the contents of `path` with `bytes` without truncating it first.
///
/// - Symlinks are followed: the link's target is replaced, the link is kept.
/// - Unix permission bits of an existing document are kept.
/// - When the temporary file cannot be created (directory not writable) or the
///   rename is refused (e.g. another Windows program holds the file open without
///   delete sharing), it falls back to the previous in-place write, so a save that
///   worked before still works.
///
/// If writing the new bytes fails, the document is left untouched and the
/// temporary file is removed.
pub fn write_replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    replace_with(path, |file| file.write_all(bytes), bytes)
}

/// [`write_replace`] with the write step injectable for tests.
fn replace_with(
    path: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
    fallback_bytes: &[u8],
) -> io::Result<()> {
    let target = resolve_symlink(path);
    let dir = match target.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir.to_path_buf(),
        _ => PathBuf::from("."),
    };

    let (temp_path, mut temp) = match create_temp_in(&dir, &target) {
        Ok(created) => created,
        Err(e) => {
            warn!(
                "Cannot create a temporary file next to {} ({}); saving in place",
                target.display(),
                e
            );
            return fs::write(&target, fallback_bytes);
        }
    };

    let written = write(&mut temp).and_then(|()| temp.sync_all());
    drop(temp);
    if let Err(e) = written {
        let _ = fs::remove_file(&temp_path);
        return Err(e);
    }

    copy_permissions(&target, &temp_path);

    match fs::rename(&temp_path, &target) {
        Ok(()) => {
            sync_dir(&dir);
            Ok(())
        }
        Err(e) => {
            let _ = fs::remove_file(&temp_path);
            warn!(
                "Cannot replace {} atomically ({}); saving in place",
                target.display(),
                e
            );
            fs::write(&target, fallback_bytes)
        }
    }
}

/// The file a save must replace: the target of a symlink, otherwise `path` itself.
fn resolve_symlink(path: &Path) -> PathBuf {
    let is_link = fs::symlink_metadata(path)
        .map(|meta| meta.file_type().is_symlink())
        .unwrap_or(false);
    if is_link {
        fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
    } else {
        path.to_path_buf()
    }
}

/// Create a new, uniquely named temporary file in `dir` for a save of `target`.
fn create_temp_in(dir: &Path, target: &Path) -> io::Result<(PathBuf, File)> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let name: String = target
        .file_name()
        .map(|n| n.to_string_lossy().chars().take(MAX_NAME_IN_TEMP).collect())
        .unwrap_or_default();
    let mut last_err = None;
    for _ in 0..16 {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp_path = dir.join(format!(
            "{SAVE_TEMP_PREFIX}{name}-{}-{n}{SAVE_TEMP_SUFFIX}",
            std::process::id()
        ));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
        {
            Ok(file) => return Ok((temp_path, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => last_err = Some(e),
            Err(e) => return Err(e),
        }
    }
    Err(last_err.unwrap_or_else(|| io::Error::other("no free temporary file name")))
}

/// Give the new file the existing document's permission bits (Unix only).
///
/// On Windows the only portable permission is the read-only flag; copying it would
/// make the rename fail, and a read-only document already fails the save as before.
#[cfg(unix)]
fn copy_permissions(target: &Path, temp_path: &Path) {
    if let Ok(meta) = fs::metadata(target) {
        let _ = fs::set_permissions(temp_path, meta.permissions());
    }
}

#[cfg(not(unix))]
fn copy_permissions(_target: &Path, _temp_path: &Path) {}

/// Make the rename itself durable (Unix only; Windows has no directory fsync).
#[cfg(unix)]
fn sync_dir(dir: &Path) {
    if let Ok(handle) = File::open(dir) {
        let _ = handle.sync_all();
    }
}

#[cfg(not(unix))]
fn sync_dir(_dir: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn leftover_temp_files(dir: &Path) -> Vec<PathBuf> {
        fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| is_save_temp_file(p))
            .collect()
    }

    #[test]
    fn replaces_existing_content() {
        let dir = TempDir::new().unwrap();
        let doc = dir.path().join("note.md");
        fs::write(&doc, "old content that is longer than the new one").unwrap();

        write_replace(&doc, b"new").unwrap();

        assert_eq!(fs::read(&doc).unwrap(), b"new");
        assert!(leftover_temp_files(dir.path()).is_empty());
    }

    #[test]
    fn creates_missing_file() {
        let dir = TempDir::new().unwrap();
        let doc = dir.path().join("new.md");

        write_replace(&doc, b"# hello\n").unwrap();

        assert_eq!(fs::read(&doc).unwrap(), b"# hello\n");
        assert!(leftover_temp_files(dir.path()).is_empty());
    }

    #[test]
    fn failed_write_keeps_original_document() {
        // The #207 scenario: the write fails part way (disk full, I/O error).
        let dir = TempDir::new().unwrap();
        let doc = dir.path().join("note.md");
        fs::write(&doc, "precious original").unwrap();

        let result = replace_with(
            &doc,
            |file| {
                file.write_all(b"partial ")?;
                Err(io::Error::other("simulated disk full"))
            },
            b"unused",
        );

        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&doc).unwrap(), "precious original");
        assert!(leftover_temp_files(dir.path()).is_empty());
    }

    #[test]
    fn save_temp_file_names_are_recognized() {
        assert!(is_save_temp_file(Path::new(
            "/w/.ferrite-save-note.md-123-0.tmp"
        )));
        assert!(!is_save_temp_file(Path::new("/w/note.md")));
        assert!(!is_save_temp_file(Path::new("/w/.ferrite-save-note.md")));
    }

    #[cfg(unix)]
    #[test]
    fn keeps_unix_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let dir = TempDir::new().unwrap();
        let doc = dir.path().join("script.md");
        fs::write(&doc, "old").unwrap();
        fs::set_permissions(&doc, fs::Permissions::from_mode(0o640)).unwrap();

        write_replace(&doc, b"new").unwrap();

        let mode = fs::metadata(&doc).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o640);
    }

    #[cfg(unix)]
    #[test]
    fn follows_symlink_and_keeps_it() {
        let dir = TempDir::new().unwrap();
        let real = dir.path().join("real.md");
        let link = dir.path().join("link.md");
        fs::write(&real, "old").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();

        write_replace(&link, b"new").unwrap();

        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        assert_eq!(fs::read(&real).unwrap(), b"new");
    }
}
