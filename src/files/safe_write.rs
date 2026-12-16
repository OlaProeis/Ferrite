//! Crash-safe document saves (#207).
//!
//! A save used to be `std::fs::write(path, bytes)`, which truncates the document
//! before the new bytes are on disk: a failed or interrupted write (disk full, I/O
//! error, power loss) left the file empty or partial. [`write_replace`] writes the
//! new bytes to a temporary file in the same directory, flushes it, and only then
//! replaces the document with it, so the old version stays intact until the new
//! one is complete.
//!
//! Nothing here ever writes the document in place. When the temporary file cannot
//! be created or the replace is refused, the save fails and the document keeps its
//! previous contents; the editor still holds the unsaved text.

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
/// Symlink hops followed before a save gives up (the usual OS limit).
const MAX_SYMLINK_HOPS: usize = 40;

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
/// - Symlinks are followed: the link's final target is replaced, the link is kept.
///   A link that cannot be resolved fails the save instead of replacing the link.
/// - On Windows an existing document is replaced with `ReplaceFileW`, which keeps
///   its ACL, EFS encryption, attributes and alternate data streams (including
///   Mark-of-the-Web). A sharing violation (antivirus, indexer, sync client) is
///   retried briefly.
/// - Unix permission bits of an existing document are kept.
///
/// On any error the document keeps its previous contents. The temporary file is
/// removed only once it is no longer needed: if a failed replace left the
/// document missing, the temporary file (the only copy of the new bytes on disk)
/// is renamed into place, or kept and named in the error.
pub fn write_replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    replace_with(
        path,
        create_temp_in,
        |file| file.write_all(bytes),
        replace_file,
    )
}

/// [`write_replace`] with each step injectable for tests.
fn replace_with(
    path: &Path,
    create: impl FnOnce(&Path, &Path) -> io::Result<(PathBuf, File)>,
    write: impl FnOnce(&mut File) -> io::Result<()>,
    replace: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    let target = resolve_symlink(path)?;
    let dir = match target.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir.to_path_buf(),
        _ => PathBuf::from("."),
    };

    let (temp_path, mut temp) = create(&dir, &target).map_err(|e| {
        io::Error::new(
            e.kind(),
            format!(
                "cannot create a temporary file next to {} ({e}); the file was not changed",
                target.display()
            ),
        )
    })?;

    let written = write(&mut temp).and_then(|()| temp.sync_all());
    drop(temp);
    if let Err(e) = written {
        let _ = fs::remove_file(&temp_path);
        return Err(e);
    }

    copy_permissions(&target, &temp_path);

    let replaced = replace(&temp_path, &target);
    match replaced {
        Ok(()) => {
            sync_dir(&dir);
            Ok(())
        }
        Err(e) => Err(recover_failed_replace(&temp_path, &target, e)),
    }
}

/// Clean up after `replace` failed, and return the error to report.
///
/// While the document is still there it holds its previous contents, and the
/// temporary file can go. If it is gone (a replace that failed half way), the
/// temporary file is the only copy on disk: move it into place, or keep it.
fn recover_failed_replace(temp_path: &Path, target: &Path, err: io::Error) -> io::Error {
    if fs::symlink_metadata(target).is_ok() {
        let _ = fs::remove_file(temp_path);
        return io::Error::new(
            err.kind(),
            format!(
                "cannot replace {} ({err}); the file was not changed",
                target.display()
            ),
        );
    }
    match fs::rename(temp_path, target) {
        Ok(()) => {
            warn!(
                "Replacing {} failed ({}) after removing it; the new version was moved into place",
                target.display(),
                err
            );
            io::Error::new(
                err.kind(),
                format!(
                    "{} was saved, but its file attributes could not be kept ({err})",
                    target.display()
                ),
            )
        }
        Err(rename_err) => io::Error::new(
            err.kind(),
            format!(
                "cannot replace {} ({err}, then {rename_err}); the new contents are in {}",
                target.display(),
                temp_path.display()
            ),
        ),
    }
}

/// The file a save must replace: the final target of a symlink chain, otherwise
/// `path` itself.
///
/// Resolved link by link with `read_link`, so a dangling link resolves to the file
/// it names (created by the save). Never falls back to the link itself: replacing
/// it would turn the link into a regular file.
fn resolve_symlink(path: &Path) -> io::Result<PathBuf> {
    let mut current = path.to_path_buf();
    for _ in 0..MAX_SYMLINK_HOPS {
        let is_link = match fs::symlink_metadata(&current) {
            Ok(meta) => meta.file_type().is_symlink(),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(current),
            Err(e) => return Err(e),
        };
        if !is_link {
            return Ok(current);
        }
        let link = fs::read_link(&current).map_err(|e| {
            io::Error::new(
                e.kind(),
                format!("cannot resolve the link {} ({e})", current.display()),
            )
        })?;
        current = match current.parent() {
            Some(parent) if link.is_relative() => parent.join(link),
            _ => link,
        };
    }
    Err(io::Error::other(format!(
        "too many levels of symbolic links at {}",
        path.display()
    )))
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

/// Move the finished temporary file over the document.
#[cfg(not(windows))]
fn replace_file(temp_path: &Path, target: &Path) -> io::Result<()> {
    fs::rename(temp_path, target)
}

/// Move the finished temporary file over the document.
///
/// An existing document is replaced with `ReplaceFileW`, which carries its
/// security descriptor, EFS state, attributes and alternate data streams over to
/// the new file; a plain rename would drop them. A new document is renamed.
/// Errors that another program's short-lived handle causes are retried.
#[cfg(windows)]
fn replace_file(temp_path: &Path, target: &Path) -> io::Result<()> {
    use std::time::Duration;
    const RETRY_DELAYS_MS: [u64; 6] = [10, 25, 50, 100, 150, 250];

    let mut delays = RETRY_DELAYS_MS.iter();
    loop {
        let result = if target.exists() {
            replace_existing_file(temp_path, target)
        } else {
            fs::rename(temp_path, target)
        };
        match result {
            Err(e) if is_transient_sharing_error(&e) => match delays.next() {
                Some(ms) => std::thread::sleep(Duration::from_millis(*ms)),
                None => return Err(e),
            },
            other => return other,
        }
    }
}

#[cfg(windows)]
fn replace_existing_file(temp_path: &Path, target: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{ReplaceFileW, REPLACEFILE_IGNORE_MERGE_ERRORS};

    let wide = |p: &Path| -> Vec<u16> { p.as_os_str().encode_wide().chain(Some(0)).collect() };
    let target_w = wide(target);
    let temp_w = wide(temp_path);
    // SAFETY: both strings are NUL-terminated and outlive the call; no backup
    // file, and the reserved pointers are null.
    unsafe {
        ReplaceFileW(
            PCWSTR(target_w.as_ptr()),
            PCWSTR(temp_w.as_ptr()),
            PCWSTR::null(),
            REPLACEFILE_IGNORE_MERGE_ERRORS,
            None,
            None,
        )
    }
    .map_err(|e| {
        // A Win32 error comes back as HRESULT 0x8007xxxx; keep the Win32 code so
        // `io::Error::kind()` and the retry check see it.
        let hr = e.code().0 as u32;
        if hr & 0xFFFF_0000 == 0x8007_0000 {
            io::Error::from_raw_os_error((hr & 0xFFFF) as i32)
        } else {
            io::Error::other(e)
        }
    })
}

/// Errors caused by another process holding the file open for a moment.
#[cfg(windows)]
fn is_transient_sharing_error(e: &io::Error) -> bool {
    const ERROR_ACCESS_DENIED: i32 = 5;
    const ERROR_SHARING_VIOLATION: i32 = 32;
    const ERROR_LOCK_VIOLATION: i32 = 33;
    const ERROR_UNABLE_TO_REMOVE_REPLACED: i32 = 1175;
    matches!(
        e.raw_os_error(),
        Some(
            ERROR_ACCESS_DENIED
                | ERROR_SHARING_VIOLATION
                | ERROR_LOCK_VIOLATION
                | ERROR_UNABLE_TO_REMOVE_REPLACED
        )
    )
}

/// Give the new file the existing document's permission bits (Unix only).
///
/// On Windows `ReplaceFileW` carries the document's attributes and ACL over.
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
            create_temp_in,
            |file| {
                file.write_all(b"partial ")?;
                Err(io::Error::other("simulated disk full"))
            },
            replace_file,
        );

        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&doc).unwrap(), "precious original");
        assert!(leftover_temp_files(dir.path()).is_empty());
    }

    #[test]
    fn failed_replace_keeps_original_document() {
        // A rename refused by another program (Windows sharing violation): the
        // document keeps its old contents and the temporary file goes.
        let dir = TempDir::new().unwrap();
        let doc = dir.path().join("note.md");
        fs::write(&doc, "precious original").unwrap();

        let result = replace_with(
            &doc,
            create_temp_in,
            |file| file.write_all(b"new"),
            |_, _| Err(io::Error::other("simulated sharing violation")),
        );

        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&doc).unwrap(), "precious original");
        assert!(leftover_temp_files(dir.path()).is_empty());
    }

    #[test]
    fn failed_temp_creation_never_writes_in_place() {
        let dir = TempDir::new().unwrap();
        let doc = dir.path().join("note.md");
        fs::write(&doc, "precious original").unwrap();

        let result = replace_with(
            &doc,
            |_, _| Err(io::Error::other("simulated read-only directory")),
            |file| file.write_all(b"new"),
            replace_file,
        );

        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&doc).unwrap(), "precious original");
    }

    #[test]
    fn replace_that_lost_the_document_moves_the_temp_into_place() {
        // The replace failed after the document was already removed: the temp is
        // the only copy of the new bytes and must end up as the document.
        let dir = TempDir::new().unwrap();
        let doc = dir.path().join("note.md");
        fs::write(&doc, "old").unwrap();

        let result = replace_with(
            &doc,
            create_temp_in,
            |file| file.write_all(b"new"),
            |_, target| {
                fs::remove_file(target)?;
                Err(io::Error::other(
                    "simulated failure after removing the target",
                ))
            },
        );

        assert!(result.is_err(), "the lost attributes are reported");
        assert_eq!(fs::read(&doc).unwrap(), b"new");
        assert!(leftover_temp_files(dir.path()).is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn keeps_alternate_data_streams_on_windows() {
        // Mark-of-the-Web lives in the `Zone.Identifier` stream.
        let dir = TempDir::new().unwrap();
        let doc = dir.path().join("note.md");
        fs::write(&doc, "old").unwrap();
        let zone = dir.path().join("note.md:Zone.Identifier");
        if fs::write(&zone, "[ZoneTransfer]\r\nZoneId=3\r\n").is_err() {
            return; // not NTFS: no alternate data streams to keep
        }

        write_replace(&doc, b"new").unwrap();

        assert_eq!(fs::read(&doc).unwrap(), b"new");
        assert_eq!(
            fs::read_to_string(&zone).unwrap(),
            "[ZoneTransfer]\r\nZoneId=3\r\n"
        );
        assert!(leftover_temp_files(dir.path()).is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn keeps_file_attributes_on_windows() {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
        let dir = TempDir::new().unwrap();
        let doc = dir.path().join("note.md");
        fs::write(&doc, "old").unwrap();
        let status = std::process::Command::new("attrib")
            .arg("+h")
            .arg(&doc)
            .status();
        if !status.is_ok_and(|s| s.success()) {
            return;
        }

        write_replace(&doc, b"new").unwrap();

        assert_eq!(fs::read(&doc).unwrap(), b"new");
        let attrs = fs::metadata(&doc).unwrap().file_attributes();
        assert_ne!(attrs & FILE_ATTRIBUTE_HIDDEN, 0, "hidden attribute kept");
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

        assert!(fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink());
        assert_eq!(fs::read(&real).unwrap(), b"new");
    }

    #[cfg(unix)]
    #[test]
    fn dangling_and_chained_symlinks_keep_the_link() {
        let dir = TempDir::new().unwrap();
        let real = dir.path().join("sub").join("real.md");
        fs::create_dir(dir.path().join("sub")).unwrap();
        let hop = dir.path().join("hop.md");
        let link = dir.path().join("link.md");
        std::os::unix::fs::symlink("sub/real.md", &hop).unwrap();
        std::os::unix::fs::symlink("hop.md", &link).unwrap();

        // `real.md` does not exist yet: canonicalize would fail here.
        write_replace(&link, b"new").unwrap();

        assert!(fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink());
        assert!(fs::symlink_metadata(&hop).unwrap().file_type().is_symlink());
        assert_eq!(fs::read(&real).unwrap(), b"new");
    }

    #[cfg(unix)]
    #[test]
    fn symlink_loop_fails_without_replacing_the_link() {
        let dir = TempDir::new().unwrap();
        let a = dir.path().join("a.md");
        let b = dir.path().join("b.md");
        std::os::unix::fs::symlink("b.md", &a).unwrap();
        std::os::unix::fs::symlink("a.md", &b).unwrap();

        assert!(write_replace(&a, b"new").is_err());
        assert!(fs::symlink_metadata(&a).unwrap().file_type().is_symlink());
    }
}
