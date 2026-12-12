//! Family, subfamily, and weight read from TrueType / OpenType bytes.
//!
//! Reads the `name` table and, when present, `OS/2.usWeightClass`. No
//! fontconfig, FreeType, DirectWrite, or Core Text.
//!
//! A variable font's default instance is the file as a whole, the same choice
//! as font-kit `Properties::new()`. This parser does not select a named instance.

use std::ops::Range;

/// One face inside a font file or a `ttcf` collection.
///
/// For a single sfnt, [`Self::byte_range`] is the whole buffer and
/// [`Self::face_index`] is 0. A collection shares tables across faces, so every
/// face reports the whole file together with its index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontFace {
    /// Typographic family (name id 16) when present, otherwise font family (name id 1).
    pub family: String,
    /// Typographic subfamily (name id 17) when present, otherwise font subfamily (name id 2).
    pub subfamily: String,
    /// `OS/2` `usWeightClass`, or `None` when the table is missing.
    pub weight: Option<u16>,
    pub face_index: u32,
    pub byte_range: Range<usize>,
}

/// The buffer is not a font, or a required table is truncated or inconsistent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontNameError {
    message: &'static str,
}

impl std::fmt::Display for FontNameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message)
    }
}

impl std::error::Error for FontNameError {}

impl FontNameError {
    fn new(message: &'static str) -> Self {
        Self { message }
    }
}

const TAG_NAME: u32 = u32::from_be_bytes(*b"name");
const TAG_OS2: u32 = u32::from_be_bytes(*b"OS/2");
const TAG_TTCF: u32 = u32::from_be_bytes(*b"ttcf");

/// Faces in `bytes`. A `ttcf` collection yields one record per face.
pub fn parse_font_faces(bytes: &[u8]) -> Result<Vec<FontFace>, FontNameError> {
    if bytes.len() >= 4 && read_u32(bytes, 0)? == TAG_TTCF {
        return parse_collection(bytes);
    }
    let face = parse_sfnt(bytes, 0, 0, 0..bytes.len())?;
    Ok(vec![face])
}

/// Faces in a TrueType / OpenType collection. A buffer that does not start
/// with `ttcf` is an error.
pub fn parse_collection(bytes: &[u8]) -> Result<Vec<FontFace>, FontNameError> {
    if bytes.len() < 12 || read_u32(bytes, 0)? != TAG_TTCF {
        return Err(FontNameError::new("not a font collection"));
    }
    let num_fonts = read_u32(bytes, 8)? as usize;
    let offsets_end = 12usize
        .checked_add(num_fonts.checked_mul(4).ok_or_else(|| FontNameError::new("collection too large"))?)
        .ok_or_else(|| FontNameError::new("collection too large"))?;
    if bytes.len() < offsets_end {
        return Err(FontNameError::new("truncated font collection"));
    }
    let whole = 0..bytes.len();
    let mut faces = Vec::with_capacity(num_fonts);
    for index in 0..num_fonts {
        let offset = read_u32(bytes, 12 + index * 4)? as usize;
        if offset >= bytes.len() {
            return Err(FontNameError::new("collection face offset out of range"));
        }
        faces.push(parse_sfnt(bytes, offset, index as u32, whole.clone())?);
    }
    Ok(faces)
}

fn parse_sfnt(
    bytes: &[u8],
    base: usize,
    face_index: u32,
    byte_range: Range<usize>,
) -> Result<FontFace, FontNameError> {
    if bytes.len() < base.saturating_add(12) {
        return Err(FontNameError::new("truncated sfnt header"));
    }
    let version = read_u32(bytes, base)?;
    if !is_sfnt_version(version) {
        return Err(FontNameError::new("unrecognized sfnt version"));
    }
    let num_tables = read_u16(bytes, base + 4)? as usize;
    let records_end = base
        .checked_add(12)
        .and_then(|start| start.checked_add(num_tables.checked_mul(16)?))
        .ok_or_else(|| FontNameError::new("sfnt directory too large"))?;
    if bytes.len() < records_end {
        return Err(FontNameError::new("truncated sfnt directory"));
    }

    let mut name_slice: Option<&[u8]> = None;
    let mut weight = None;
    for i in 0..num_tables {
        let rec = base + 12 + i * 16;
        let tag = read_u32(bytes, rec)?;
        let offset = read_u32(bytes, rec + 8)? as usize;
        let length = read_u32(bytes, rec + 12)? as usize;
        let end = offset
            .checked_add(length)
            .ok_or_else(|| FontNameError::new("table extent overflow"))?;
        if end > bytes.len() {
            return Err(FontNameError::new("table extends past file"));
        }
        if tag == TAG_NAME {
            name_slice = Some(&bytes[offset..end]);
        } else if tag == TAG_OS2 && length >= 6 {
            weight = Some(read_u16(bytes, offset + 4)?);
        }
    }

    let name = name_slice.ok_or_else(|| FontNameError::new("missing name table"))?;
    let (family, subfamily) = read_family(name)?;
    Ok(FontFace {
        family,
        subfamily,
        weight,
        face_index,
        byte_range,
    })
}

fn is_sfnt_version(version: u32) -> bool {
    version == 0x0001_0000
        || version == u32::from_be_bytes(*b"OTTO")
        || version == u32::from_be_bytes(*b"true")
        || version == u32::from_be_bytes(*b"typ1")
}

struct NamePick {
    text: String,
    score: u8,
}

fn read_family(table: &[u8]) -> Result<(String, String), FontNameError> {
    if table.len() < 6 {
        return Err(FontNameError::new("truncated name table"));
    }
    let count = read_u16(table, 2)? as usize;
    let string_offset = read_u16(table, 4)? as usize;
    let records_end = 6usize
        .checked_add(count.checked_mul(12).ok_or_else(|| FontNameError::new("name table too large"))?)
        .ok_or_else(|| FontNameError::new("name table too large"))?;
    if table.len() < records_end {
        return Err(FontNameError::new("truncated name records"));
    }

    let mut family_1 = None;
    let mut family_16 = None;
    let mut sub_2 = None;
    let mut sub_17 = None;

    for i in 0..count {
        let rec = 6 + i * 12;
        let platform = read_u16(table, rec)?;
        let encoding = read_u16(table, rec + 2)?;
        let language = read_u16(table, rec + 4)?;
        let name_id = read_u16(table, rec + 6)?;
        let length = read_u16(table, rec + 8)? as usize;
        let offset = read_u16(table, rec + 10)? as usize;
        let Some(score) = name_score(platform, encoding, language) else {
            continue;
        };
        if !matches!(name_id, 1 | 2 | 16 | 17) {
            continue;
        }
        let start = string_offset
            .checked_add(offset)
            .ok_or_else(|| FontNameError::new("name string offset overflow"))?;
        let end = start
            .checked_add(length)
            .ok_or_else(|| FontNameError::new("name string length overflow"))?;
        if end > table.len() {
            return Err(FontNameError::new("name string extends past table"));
        }
        let Some(text) = decode_name(platform, &table[start..end]) else {
            continue;
        };
        if text.is_empty() {
            continue;
        }
        let slot = match name_id {
            1 => &mut family_1,
            16 => &mut family_16,
            2 => &mut sub_2,
            17 => &mut sub_17,
            _ => continue,
        };
        consider(slot, text, score);
    }

    let family = family_16
        .or(family_1)
        .map(|pick| pick.text)
        .ok_or_else(|| FontNameError::new("no family name"))?;
    let subfamily = sub_17.or(sub_2).map(|pick| pick.text).unwrap_or_default();
    Ok((family, subfamily))
}

/// Lower is better. Windows Unicode English, then any Windows Unicode,
/// then Unicode-platform UTF-8, then Macintosh UTF-8.
fn name_score(platform: u16, encoding: u16, language: u16) -> Option<u8> {
    match (platform, encoding) {
        (3, 1) if language == 0x0409 => Some(0),
        (3, 1) => Some(1),
        (0, _) => Some(2),
        (1, _) => Some(3),
        _ => None,
    }
}

fn consider(slot: &mut Option<NamePick>, text: String, score: u8) {
    if slot.as_ref().is_none_or(|current| score < current.score) {
        *slot = Some(NamePick { text, score });
    }
}

fn decode_name(platform: u16, bytes: &[u8]) -> Option<String> {
    let text = if platform == 3 {
        decode_utf16_be(bytes)?
    } else {
        // Platform 0 (Unicode) and platform 1 (Macintosh) records Ferrite
        // accepts are UTF-8. Platform 3 encoding 1 is UTF-16BE.
        std::str::from_utf8(bytes).ok()?.to_string()
    };
    Some(text.trim_matches('\0').trim().to_string())
}

fn decode_utf16_be(bytes: &[u8]) -> Option<String> {
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
        .collect();
    String::from_utf16(&units).ok()
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, FontNameError> {
    let end = offset
        .checked_add(2)
        .ok_or_else(|| FontNameError::new("read past end"))?;
    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| FontNameError::new("read past end"))?;
    Ok(u16::from_be_bytes([slice[0], slice[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, FontNameError> {
    let end = offset
        .checked_add(4)
        .ok_or_else(|| FontNameError::new("read past end"))?;
    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| FontNameError::new("read past end"))?;
    Ok(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

#[cfg(test)]
mod tests {
    use super::{parse_collection, parse_font_faces};

    #[test]
    fn bundled_inter_family_and_weight() {
        let bytes = include_bytes!("../../assets/fonts/Inter-Regular.ttf");
        let faces = parse_font_faces(bytes).expect("Inter-Regular.ttf");
        assert_eq!(faces.len(), 1);
        let face = &faces[0];
        assert_eq!(face.family, "Inter");
        assert_eq!(face.subfamily, "Regular");
        assert_eq!(face.weight, Some(400));
        assert_eq!(face.face_index, 0);
        assert_eq!(face.byte_range, 0..bytes.len());
    }

    #[test]
    fn truncated_or_non_font_is_err() {
        assert!(parse_font_faces(b"").is_err());
        assert!(parse_font_faces(b"OTTO").is_err());
        assert!(parse_font_faces(b"this is not a font file").is_err());
        assert!(parse_font_faces(b"ttcf").is_err());
    }

    #[test]
    fn collection_parser_rejects_non_collection_header() {
        assert!(parse_collection(b"OTTO\x00\x01\x00\x00").is_err());
        assert!(parse_collection(b"not a collection").is_err());
        assert!(parse_collection(&[0, 1, 0, 0, 0, 0, 0, 0]).is_err());
    }
}
