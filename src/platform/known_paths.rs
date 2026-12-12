//! Config and home directory resolution matching `dirs` 5.x env semantics.

use std::path::{Path, PathBuf};

/// User home directory: `HOME`, then `USERPROFILE`. Missing or empty → `None`.
pub fn home_dir() -> Option<PathBuf> {
    home_dir_from(|key| std::env::var(key).ok())
}

/// Platform config base directory (without app name). See [`config_dir_for_os`].
pub fn config_dir() -> Option<PathBuf> {
    config_dir_for_os(std::env::consts::OS, home_dir(), |key| std::env::var(key).ok())
}

/// Pure resolver for tests and cross-platform assertions.
pub fn config_dir_for_os(
    target_os: &str,
    home: Option<PathBuf>,
    get_var: impl Fn(&str) -> Option<String>,
) -> Option<PathBuf> {
    match target_os {
        "windows" => get_var("APPDATA")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from),
        "macos" => home.map(|h| h.join("Library/Application Support")),
        _ => {
            if let Some(xdg) = get_var("XDG_CONFIG_HOME") {
                if !xdg.is_empty() {
                    let path = PathBuf::from(&xdg);
                    if is_unix_absolute_path(&path) {
                        return Some(path);
                    }
                }
            }
            home.map(|h| h.join(".config"))
        }
    }
}

/// Pure home resolution for tests.
pub fn home_dir_from(get_var: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    for key in ["HOME", "USERPROFILE"] {
        if let Some(value) = get_var(key) {
            if !value.is_empty() {
                return Some(PathBuf::from(value));
            }
        }
    }
    None
}

/// XDG base-dir spec: only a leading `/` counts as absolute (not host `Path::is_absolute()`).
fn is_unix_absolute_path(path: &Path) -> bool {
    path.as_os_str()
        .to_str()
        .is_some_and(|s| s.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use super::{config_dir_for_os, home_dir_from};
    use std::path::PathBuf;

    fn vars<'a>(map: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |key| {
            map.iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| (*v).to_string())
        }
    }

    fn vars_opt<'a>(
        map: &'a [(&'a str, Option<&'a str>)],
    ) -> impl Fn(&str) -> Option<String> + 'a {
        move |key| {
            map.iter()
                .find(|(k, _)| *k == key)
                .and_then(|(_, v)| v.map(|s| s.to_string()))
        }
    }

    #[test]
    fn home_prefers_home_over_userprofile() {
        let home = home_dir_from(vars(&[
            ("HOME", "/h"),
            ("USERPROFILE", "C:\\Users\\x"),
        ]));
        assert_eq!(home, Some(PathBuf::from("/h")));
    }

    #[test]
    fn home_falls_back_to_userprofile() {
        let home = home_dir_from(vars(&[("USERPROFILE", "C:\\Users\\u")]));
        assert_eq!(home, Some(PathBuf::from("C:\\Users\\u")));
    }

    #[test]
    fn home_empty_or_missing_is_none() {
        assert_eq!(home_dir_from(vars(&[("HOME", "")])), None);
        assert_eq!(home_dir_from(vars_opt(&[("HOME", None)])), None);
    }

    #[test]
    fn windows_config_uses_appdata_only() {
        let cfg = config_dir_for_os(
            "windows",
            None,
            vars(&[("APPDATA", "C:\\Users\\u\\AppData\\Roaming")]),
        );
        assert_eq!(cfg, Some(PathBuf::from("C:\\Users\\u\\AppData\\Roaming")));
    }

    #[test]
    fn windows_config_empty_appdata_is_none() {
        assert_eq!(
            config_dir_for_os("windows", None, vars(&[("APPDATA", "")])),
            None
        );
        assert_eq!(
            config_dir_for_os("windows", None, vars_opt(&[("APPDATA", None)])),
            None
        );
    }

    #[test]
    fn macos_config_joins_application_support() {
        let home = PathBuf::from("/Users/me");
        let cfg = config_dir_for_os("macos", Some(home), vars(&[]));
        assert_eq!(
            cfg,
            Some(PathBuf::from("/Users/me/Library/Application Support"))
        );
    }

    #[test]
    fn macos_config_without_home_is_none() {
        assert_eq!(config_dir_for_os("macos", None, vars(&[])), None);
    }

    #[test]
    fn unix_uses_absolute_xdg_config_home() {
        let cfg = config_dir_for_os(
            "linux",
            Some(PathBuf::from("/home/u")),
            vars(&[("XDG_CONFIG_HOME", "/cfg")]),
        );
        assert_eq!(cfg, Some(PathBuf::from("/cfg")));
    }

    #[test]
    fn unix_relative_xdg_falls_back_to_dot_config() {
        let home = PathBuf::from("/home/u");
        let cfg = config_dir_for_os(
            "linux",
            Some(home),
            vars(&[("XDG_CONFIG_HOME", "relative")]),
        );
        assert_eq!(cfg, Some(PathBuf::from("/home/u/.config")));
    }

    #[test]
    fn unix_default_dot_config_without_xdg() {
        let home = PathBuf::from("/home/u");
        let cfg = config_dir_for_os("linux", Some(home), vars(&[]));
        assert_eq!(cfg, Some(PathBuf::from("/home/u/.config")));
    }

    #[test]
    fn unix_without_home_and_no_xdg_is_none() {
        assert_eq!(config_dir_for_os("linux", None, vars(&[])), None);
    }
}