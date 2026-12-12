# Installed font families from platform directories

`platform::system_fonts` walks OS font folders for family names and face bytes. `fonts::list_system_fonts`, `fonts::is_font_available`, and system-font loading call this module. `font-kit` is not a dependency.

## API

`src/platform/system_fonts.rs`:

| Item | Role |
|------|------|
| `list_system_fonts()` | `OnceLock` cache of families under [`platform_font_directories`]. |
| `collect_families(roots)` | Same filter and sort for an explicit directory list (tests). |
| `accept_family_name` | Drops names that start with `.` or `System`, or contain `LastResort`. |
| `platform_font_directories` | OS folder list for the current process. |
| `load_system_font_by_name(family)` | Owned bytes for a case-insensitive family match under the OS folders. |
| `load_family_from_directories(family, roots)` | Same selection, limited to `roots` (tests). |

Names come from `font_name::parse_font_faces` (name id 16, else 1). Empty family strings are skipped. Files that fail to parse or to read are skipped.

## Walk

The walker uses an explicit queue. A directory whose canonical path was already visited is skipped, so a symlink cycle cannot loop. Only files whose extension is `.ttf`, `.otf`, `.ttc`, or `.otc` (ASCII case-insensitive) are opened. Subdirectories are entered. Exact duplicate names collapse; order is `to_lowercase`.

## Directories

| OS | Paths |
|----|--------|
| Windows | `%WINDIR%\Fonts`, `%LOCALAPPDATA%\Microsoft\Windows\Fonts` |
| macOS | `/System/Library/Fonts`, `/Library/Fonts`, `~/Library/Fonts` |
| Linux | `$XDG_DATA_HOME/fonts` or `~/.local/share/fonts`, `/usr/local/share/fonts`, `/usr/share/fonts`, and each `$XDG_DATA_DIRS` entry's `fonts` subdirectory (default `/usr/local/share:/usr/share`) |

Missing environment variables or directories are skipped. CSS generic families such as `sans-serif` are not resolved.

## Face selection

Among faces whose family matches (ASCII case-insensitive), the loader prefers subfamily Regular (name id 17, otherwise name id 2), then `OS/2` weight 400, then the first face of that family. A variable font returns the file's default instance (the face byte range, which is the whole file). A missing family is `Err`.

`fonts::load_system_font_by_name` still rejects `ttcf` collections for custom fonts. Emoji loading may keep those bytes and sets face index 0. CJK and other script fallbacks take the selected file bytes without that collection check.

## Tests

`cargo test system_fonts` copies `assets/fonts/Inter-Regular.ttf` into a temp directory next to a `.txt` file and expects only `Inter`. A second test places Inter Bold and Inter Regular in one directory and expects the Regular file bytes for `inter`, and an error for an unknown family. The suite also checks the name filter, case-insensitive sort, and the per-OS directory lists.
