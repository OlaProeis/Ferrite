//! Installed font family names and face bytes from platform font directories.
//!
//! Walks each directory with an explicit stack (a symlink cycle cannot grow
//! the call stack) and skips a directory whose canonical path was already
//! visited. Only `.ttf`, `.otf`, `.ttc`, and `.otc` files are opened. Names
//! come from [`super::font_name::parse_font_faces`] (name id 16, else 1).
//!
//! [`load_system_font_by_name`] matches the family case-insensitively. Among
//! those faces it prefers subfamily Regular (name id 17, otherwise name id 2),
//! then `OS/2` weight 400, then the first face of that family. A variable
//! font returns the file's default instance (the face byte range, which is
//! the whole file). A missing family is an error.

use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use super::font_name::parse_font_faces;
use super::known_paths::home_dir;

/// Cached family list for the current OS font folders.
///
/// Sorted case-insensitively. Names that start with `.` or `System`, or that
/// contain `LastResort`, are omitted. Parse failures are skipped.
pub fn list_system_fonts() -> &'static [String] {
    static CACHE: OnceLock<Vec<String>> = OnceLock::new();
    CACHE.get_or_init(|| collect_families(&platform_font_directories()))
}

/// Family names found under `roots`, filtered and sorted like [`list_system_fonts`].
pub fn collect_families(roots: &[PathBuf]) -> Vec<String> {
    let mut names = HashSet::new();
    for family in families_in_directories(roots) {
        if accept_family_name(&family) {
            names.insert(family);
        }
    }
    sort_families(names)
}

/// Drop internal names the settings font list hides.
pub fn accept_family_name(name: &str) -> bool {
    !name.starts_with('.') && !name.starts_with("System") && !name.contains("LastResort")
}

fn sort_families(names: HashSet<String>) -> Vec<String> {
    let mut sorted: Vec<String> = names.into_iter().collect();
    sorted.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    sorted
}

fn families_in_directories(roots: &[PathBuf]) -> Vec<String> {
    let mut names = Vec::new();
    visit_font_files(roots, |path| {
        push_families_from_file(path, &mut names);
        false
    });
    names
}

/// Owned bytes for `family` under the OS font folders.
///
/// See the module comment for the Regular-then-400 selection.
pub fn load_system_font_by_name(family: &str) -> Result<Vec<u8>, String> {
    load_family_from_directories(family, &platform_font_directories())
}

/// Same selection as [`load_system_font_by_name`], limited to `roots`.
pub fn load_family_from_directories(family: &str, roots: &[PathBuf]) -> Result<Vec<u8>, String> {
    let mut best: Option<(u8, Vec<u8>)> = None;
    visit_font_files(roots, |path| {
        let Ok(bytes) = std::fs::read(path) else {
            return false;
        };
        let Ok(faces) = parse_font_faces(&bytes) else {
            return false;
        };
        for face in faces {
            if !face.family.eq_ignore_ascii_case(family) {
                continue;
            }
            let rank = face_preference_rank(&face.subfamily, face.weight);
            let replace = best.as_ref().is_none_or(|(prev, _)| rank < *prev);
            if replace {
                let slice = bytes.get(face.byte_range.clone()).unwrap_or(&bytes[..]);
                best = Some((rank, slice.to_vec()));
            }
            if rank == 0 {
                return true;
            }
        }
        false
    });
    best.map(|(_, bytes)| bytes)
        .ok_or_else(|| format!("font family '{family}' not found"))
}

/// Lower is better: Regular, then weight 400, then any other face.
fn face_preference_rank(subfamily: &str, weight: Option<u16>) -> u8 {
    if subfamily.eq_ignore_ascii_case("Regular") {
        0
    } else if weight == Some(400) {
        1
    } else {
        2
    }
}

/// `visit` returns `true` to stop the walk.
fn visit_font_files(roots: &[PathBuf], mut visit: impl FnMut(&Path) -> bool) {
    let mut queue: VecDeque<PathBuf> = roots.iter().cloned().collect();
    let mut seen: HashSet<PathBuf> = HashSet::new();

    while let Some(dir) = queue.pop_front() {
        let Ok(canon) = std::fs::canonicalize(&dir) else {
            continue;
        };
        if !seen.insert(canon) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_symlink() {
                match std::fs::metadata(&path) {
                    Ok(meta) if meta.is_dir() => queue.push_back(path),
                    Ok(meta) if meta.is_file() => {
                        if is_font_filename(&path) && visit(&path) {
                            return;
                        }
                    }
                    _ => {}
                }
            } else if file_type.is_dir() {
                queue.push_back(path);
            } else if file_type.is_file() && is_font_filename(&path) && visit(&path) {
                return;
            }
        }
    }
}

fn push_families_from_file(path: &Path, names: &mut Vec<String>) {
    let Ok(bytes) = std::fs::read(path) else {
        return;
    };
    let Ok(faces) = parse_font_faces(&bytes) else {
        return;
    };
    for face in faces {
        if !face.family.is_empty() {
            names.push(face.family);
        }
    }
}

fn is_font_filename(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| matches!(ext.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc" | "otc"))
}

/// OS font folders for this process. Missing directories are skipped by the walker.
pub fn platform_font_directories() -> Vec<PathBuf> {
    font_directories_for_os(std::env::consts::OS, home_dir(), |key| std::env::var(key).ok())
}

fn font_directories_for_os(
    target_os: &str,
    home: Option<PathBuf>,
    get_var: impl Fn(&str) -> Option<String>,
) -> Vec<PathBuf> {
    match target_os {
        "windows" => windows_font_directories(&get_var),
        "macos" => macos_font_directories(home),
        _ => linux_font_directories(home, &get_var),
    }
}

fn windows_font_directories(get_var: &impl Fn(&str) -> Option<String>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(windir) = non_empty(get_var("WINDIR")) {
        dirs.push(PathBuf::from(windir).join("Fonts"));
    }
    if let Some(local) = non_empty(get_var("LOCALAPPDATA")) {
        dirs.push(PathBuf::from(local).join("Microsoft").join("Windows").join("Fonts"));
    }
    dirs
}

fn macos_font_directories(home: Option<PathBuf>) -> Vec<PathBuf> {
    let mut dirs = vec![
        PathBuf::from("/System/Library/Fonts"),
        PathBuf::from("/Library/Fonts"),
    ];
    if let Some(home) = home {
        dirs.push(home.join("Library").join("Fonts"));
    }
    dirs
}

fn linux_font_directories(
    home: Option<PathBuf>,
    get_var: &impl Fn(&str) -> Option<String>,
) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    match non_empty(get_var("XDG_DATA_HOME")) {
        Some(data_home) => dirs.push(PathBuf::from(data_home).join("fonts")),
        None => {
            if let Some(home) = &home {
                dirs.push(home.join(".local").join("share").join("fonts"));
            }
        }
    }
    dirs.push(PathBuf::from("/usr/local/share/fonts"));
    dirs.push(PathBuf::from("/usr/share/fonts"));
    let data_dirs = non_empty(get_var("XDG_DATA_DIRS"))
        .unwrap_or_else(|| "/usr/local/share:/usr/share".to_string());
    for part in data_dirs.split(':') {
        if !part.is_empty() {
            dirs.push(PathBuf::from(part).join("fonts"));
        }
    }
    dirs
}

fn non_empty(value: Option<String>) -> Option<String> {
    value.filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::{
        accept_family_name, collect_families, font_directories_for_os, load_family_from_directories,
        sort_families,
    };
    use std::collections::HashSet;
    use std::path::PathBuf;

    fn vars<'a>(map: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |key| {
            map.iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| (*v).to_string())
        }
    }

    #[test]
    fn walker_lists_only_font_family_from_ttf() {
        let dir = std::env::temp_dir().join(format!(
            "ferrite-system-fonts-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("temp font dir");
        std::fs::write(
            dir.join("Inter-Regular.ttf"),
            include_bytes!("../../assets/fonts/Inter-Regular.ttf"),
        )
        .expect("copy ttf");
        std::fs::write(dir.join("notes.txt"), b"not a font").expect("txt");

        let families = collect_families(&[dir.clone()]);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(families, vec!["Inter".to_string()]);
    }

    #[test]
    fn filter_drops_hidden_system_and_last_resort_and_sorts() {
        assert!(!accept_family_name(".SFNS"));
        assert!(!accept_family_name("System Font"));
        assert!(!accept_family_name("LastResort"));
        assert!(!accept_family_name("Foo LastResort Bar"));
        assert!(accept_family_name("Inter"));

        let names = HashSet::from([
            ".Hidden".to_string(),
            "SystemUI".to_string(),
            "LastResort".to_string(),
            "Noto LastResort Sans".to_string(),
            "zeta".to_string(),
            "Alpha".to_string(),
            "beta".to_string(),
            "Alpha".to_string(),
        ]);
        assert_eq!(
            sort_families(names.into_iter().filter(|n| accept_family_name(n)).collect()),
            vec![
                "Alpha".to_string(),
                "beta".to_string(),
                "zeta".to_string()
            ]
        );
    }

    #[test]
    fn windows_font_directories() {
        let dirs = font_directories_for_os(
            "windows",
            None,
            vars(&[
                ("WINDIR", "C:\\Windows"),
                ("LOCALAPPDATA", "C:\\Users\\a\\AppData\\Local"),
            ]),
        );
        assert_eq!(
            dirs,
            vec![
                PathBuf::from("C:\\Windows").join("Fonts"),
                PathBuf::from("C:\\Users\\a\\AppData\\Local")
                    .join("Microsoft")
                    .join("Windows")
                    .join("Fonts"),
            ]
        );
    }

    #[test]
    fn macos_font_directories() {
        let dirs = font_directories_for_os("macos", Some(PathBuf::from("/Users/a")), vars(&[]));
        assert_eq!(
            dirs,
            vec![
                PathBuf::from("/System/Library/Fonts"),
                PathBuf::from("/Library/Fonts"),
                PathBuf::from("/Users/a/Library/Fonts"),
            ]
        );
    }

    #[test]
    fn linux_font_directories_use_xdg_or_defaults() {
        let home = Some(PathBuf::from("/home/a"));
        let defaults = font_directories_for_os("linux", home.clone(), vars(&[]));
        assert_eq!(
            defaults,
            vec![
                PathBuf::from("/home/a/.local/share/fonts"),
                PathBuf::from("/usr/local/share/fonts"),
                PathBuf::from("/usr/share/fonts"),
                PathBuf::from("/usr/local/share/fonts"),
                PathBuf::from("/usr/share/fonts"),
            ]
        );
        let custom = font_directories_for_os(
            "linux",
            home,
            vars(&[
                ("XDG_DATA_HOME", "/data"),
                ("XDG_DATA_DIRS", "/opt/share:/usr/share"),
            ]),
        );
        assert_eq!(custom[0], PathBuf::from("/data/fonts"));
        assert!(custom.iter().any(|p| p == &PathBuf::from("/opt/share/fonts")));
    }

    fn temp_font_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ferrite-system-fonts-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("temp font dir");
        dir
    }

    #[test]
    fn load_prefers_regular_face_and_unknown_family_is_err() {
        let dir = temp_font_dir("load");
        let regular = include_bytes!("../../assets/fonts/Inter-Regular.ttf");
        let bold = include_bytes!("../../assets/fonts/Inter-Bold.ttf");
        std::fs::write(dir.join("Inter-Bold.ttf"), bold).expect("bold");
        std::fs::write(dir.join("Inter-Regular.ttf"), regular).expect("regular");

        let loaded = load_family_from_directories("inter", &[dir.clone()]).expect("Inter");
        let missing = load_family_from_directories("No Such Family", &[dir.clone()]);
        let _ = std::fs::remove_dir_all(&dir);

        assert_eq!(loaded, regular);
        assert!(missing.is_err());
    }
}
