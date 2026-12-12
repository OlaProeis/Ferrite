# System locale without the `sys-locale` crate

`platform::get_locale` supplies a BCP-47–shaped locale string for first-run language detection and PDF default page size. It does not read Ferrite’s saved language setting.

## API

`src/platform/system_locale.rs`:

| Item | Role |
|------|------|
| `get_locale()` | `Option<String>`. OS locale after normalization, or `None`. |
| `normalize_locale_input(input)` | Pure normalizer for tests: strip `.` codeset and `@` modifier; reject `C` / `POSIX` / empty; map `_` → `-`. |

| OS | Source |
|----|--------|
| `windows` | `GetUserDefaultLocaleName` via a short `extern "system"` block (no extra Windows crate features). |
| Other | First env var among `LC_ALL`, `LC_MESSAGES`, `LANG` whose value normalizes successfully (`C` / `POSIX` entries are skipped so a later `LANG` can win). |

Example: `en_US.UTF-8@euro` → `en-US` so `PdfPageSize::locale_default` can still treat a `-us` suffix as US Letter.

## Call sites

- `Language::from_system_locale` in `config/settings.rs` — first-run language only; falls back to English when `get_locale()` is `None` or unsupported.
- `PdfPageSize::locale_default` in `export/pdf/options.rs` — lowercase tag ending in `-us` → Letter, else A4.

`from_locale_code` and the Letter/A4 rule itself are unchanged.

## Tests

`cargo test system_locale` covers the normalizer (`en_US.UTF-8@euro`, `C`, `POSIX`, empty). `cargo tree -i sys-locale` should match no package.