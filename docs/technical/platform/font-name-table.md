# OpenType name and weight from font bytes

`platform::font_name` reads family, subfamily, and weight from TTF, OTF, or TTC bytes. It does not use fontconfig, FreeType, DirectWrite, Core Text, or font-kit. Directory walking and `fonts.rs` stay out of this module.

## API

`src/platform/font_name.rs`:

| Item | Role |
|------|------|
| `parse_font_faces(bytes)` | One `FontFace` for a single sfnt. A `ttcf` header goes through the collection parser. |
| `parse_collection(bytes)` | One `FontFace` per face. A header that is not `ttcf` is `FontNameError`. |
| `FontFace` | `family`, `subfamily`, `weight`, `face_index`, `byte_range`. |
| `FontNameError` | Truncated, non-font, or missing family. Callers skip the file. No panic. |

A single sfnt uses `face_index` 0 and `byte_range` covering the whole buffer. A collection shares tables, so every face reports the whole file plus its index.

## Names and weight

- Family: name id 16 (typographic family), else name id 1.
- Subfamily: name id 17 (typographic subfamily), else name id 2. Missing subfamily is an empty string.
- Windows Unicode (platform 3, encoding 1) is UTF-16BE. Platform 0 and platform 1 records are UTF-8. English (language `0x0409`) wins over other Windows Unicode records.
- `OS/2.usWeightClass` when the table is at least 6 bytes. Otherwise `weight` is `None`.

A variable font's default instance is the file as a whole, the same choice as font-kit `Properties::new()`. This parser does not select a named instance.

## Tests

`cargo test --bin ferrite font_name` loads `assets/fonts/Inter-Regular.ttf` (`Inter` / `Regular` / weight 400), rejects a truncated or non-font buffer, and rejects a non-`ttcf` header in `parse_collection`.
