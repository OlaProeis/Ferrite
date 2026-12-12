//! OS locale for first-run language detection and PDF page-size defaults.

/// First non-empty normalized locale from the OS, or `None` on failure.
pub fn get_locale() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        return windows_user_default_locale().and_then(|raw| normalize_locale_input(&raw));
    }
    #[cfg(not(target_os = "windows"))]
    {
        for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(value) = std::env::var(key) {
                if let Some(locale) = normalize_locale_input(&value) {
                    return Some(locale);
                }
            }
        }
        None
    }
}

/// Strip codeset/modifier, reject `C`/`POSIX`, map `_` → `-` (e.g. `en_US.UTF-8@euro` → `en-US`).
pub fn normalize_locale_input(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let without_at = trimmed.split('@').next().unwrap_or(trimmed);
    let without_codeset = without_at.split('.').next().unwrap_or(without_at);
    let base = without_codeset.trim();
    if base.is_empty() || base == "C" || base == "POSIX" {
        return None;
    }
    Some(base.replace('_', "-"))
}

#[cfg(target_os = "windows")]
fn windows_user_default_locale() -> Option<String> {
    extern "system" {
        fn GetUserDefaultLocaleName(lpLocaleName: *mut u16, cchLocaleName: i32) -> i32;
    }

    const LOCALE_NAME_MAX_LENGTH: usize = 85;
    let mut buf = [0u16; LOCALE_NAME_MAX_LENGTH];
    let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), LOCALE_NAME_MAX_LENGTH as i32) };
    if len <= 1 {
        return None;
    }
    let end = len as usize - 1; // exclude null terminator
    String::from_utf16(&buf[..end]).ok()
}

#[cfg(test)]
mod tests {
    use super::normalize_locale_input;

    #[test]
    fn strips_codeset_and_modifier() {
        assert_eq!(
            normalize_locale_input("en_US.UTF-8@euro"),
            Some("en-US".to_string())
        );
    }

    #[test]
    fn c_and_posix_are_none() {
        assert_eq!(normalize_locale_input("C"), None);
        assert_eq!(normalize_locale_input("POSIX"), None);
    }

    #[test]
    fn empty_is_none() {
        assert_eq!(normalize_locale_input(""), None);
        assert_eq!(normalize_locale_input("   "), None);
    }
}