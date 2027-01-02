//! The cover picture of an EPUB, for Library cards: the manifest item marked `cover-image`, the
//! one the `<meta name="cover">` points at, or failing both an image called "cover".

use std::io::Read;
use std::path::Path;

use crate::epub::pages::{attr, resolve, tags};

struct Item {
    id: String,
    href: String,
    properties: String,
    media_type: String,
}

fn cover_href(opf: &str) -> Option<String> {
    let items: Vec<Item> = tags(opf)
        .filter(|(t, _)| t.starts_with("<item ") || t.starts_with("<item\n"))
        .filter_map(|(t, _)| {
            Some(Item {
                id: attr(t, "id")?,
                href: attr(t, "href")?,
                properties: attr(t, "properties").unwrap_or_default(),
                media_type: attr(t, "media-type").unwrap_or_default(),
            })
        })
        .collect();
    let is_image = |i: &Item| i.media_type.starts_with("image/");
    items
        .iter()
        .find(|i| i.properties.split_whitespace().any(|p| p == "cover-image"))
        .or_else(|| {
            let id = tags(opf)
                .filter(|(t, _)| t.starts_with("<meta"))
                .find(|(t, _)| attr(t, "name").as_deref() == Some("cover"))
                .and_then(|(t, _)| attr(t, "content"))?;
            items.iter().find(|i| i.id == id && is_image(i))
        })
        .or_else(|| {
            items.iter().find(|i| {
                is_image(i)
                    && (i.id.to_lowercase().contains("cover")
                        || i.href.to_lowercase().contains("cover"))
            })
        })
        .map(|i| i.href.clone())
}

/// Largest container or package document read while looking for the cover.
const MAX_XML_BYTES: u64 = 8 * 1024 * 1024;
/// Largest cover file read; real covers are a few megabytes at most.
const MAX_COVER_BYTES: u64 = 32 * 1024 * 1024;
/// Largest cover decoded, in pixels: a small file can claim a picture big enough to use up
/// the computer's memory once unpacked.
const MAX_COVER_PIXELS: u64 = 50_000_000;

fn read_entry<R: Read + std::io::Seek>(
    zip: &mut zip::ZipArchive<R>,
    name: &str,
    max: u64,
) -> Option<Vec<u8>> {
    let entry = zip.by_name(name).ok()?;
    let mut bytes = Vec::new();
    entry.take(max + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= max).then_some(bytes)
}

/// The cover image's bytes (PNG, JPEG, GIF or WebP), if the book has one whose size is sane.
/// Blocking. Read straight out of the zip, so nothing is unpacked to disk.
pub fn cover_bytes(epub: &Path) -> Option<Vec<u8>> {
    let file = std::fs::File::open(epub).ok()?;
    let mut zip = zip::ZipArchive::new(std::io::BufReader::new(file)).ok()?;
    let container = read_entry(&mut zip, "META-INF/container.xml", MAX_XML_BYTES)?;
    let container = String::from_utf8_lossy(&container);
    let opf_path = tags(&container)
        .find(|(t, _)| t.starts_with("<rootfile ") || t.starts_with("<rootfile\n"))
        .and_then(|(t, _)| attr(t, "full-path"))?;
    let opf = read_entry(&mut zip, &opf_path, MAX_XML_BYTES)?;
    let href = cover_href(&String::from_utf8_lossy(&opf))?;
    let dir = Path::new(&opf_path)
        .parent()
        .unwrap_or(Path::new(""))
        .to_path_buf();
    let (file, _) = resolve(&dir, &href);
    let bytes = read_entry(&mut zip, &file, MAX_COVER_BYTES)?;
    let (w, h) = image_size(&bytes)?;
    (w > 0 && h > 0 && w * h <= MAX_COVER_PIXELS).then_some(bytes)
}

fn be16(b: &[u8], i: usize) -> Option<u64> {
    Some(u16::from_be_bytes([*b.get(i)?, *b.get(i + 1)?]) as u64)
}

fn le16(b: &[u8], i: usize) -> Option<u64> {
    Some(u16::from_le_bytes([*b.get(i)?, *b.get(i + 1)?]) as u64)
}

fn le24(b: &[u8], i: usize) -> Option<u64> {
    Some(le16(b, i)? | (*b.get(i + 2)? as u64) << 16)
}

/// Width and height from a PNG, JPEG, GIF or WebP header, read before anything decodes the
/// picture. `None` for any other format, so only these few well-worn decoders ever see a cover.
fn image_size(b: &[u8]) -> Option<(u64, u64)> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") && b.get(12..16) == Some(b"IHDR") {
        let w = u32::from_be_bytes(b.get(16..20)?.try_into().ok()?) as u64;
        let h = u32::from_be_bytes(b.get(20..24)?.try_into().ok()?) as u64;
        return Some((w, h));
    }
    if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") {
        return Some((le16(b, 6)?, le16(b, 8)?));
    }
    if b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP") {
        return match b.get(12..16)? {
            b"VP8 " => Some((le16(b, 26)? & 0x3fff, le16(b, 28)? & 0x3fff)),
            b"VP8L" => {
                let v = u32::from_le_bytes(b.get(21..25)?.try_into().ok()?) as u64;
                Some(((v & 0x3fff) + 1, ((v >> 14) & 0x3fff) + 1))
            }
            b"VP8X" => Some((le24(b, 24)? + 1, le24(b, 27)? + 1)),
            _ => None,
        };
    }
    if b.starts_with(&[0xff, 0xd8]) {
        let mut i = 2;
        while i + 4 <= b.len() {
            if b[i] != 0xff {
                return None;
            }
            let marker = b[i + 1];
            if marker == 0xff {
                i += 1;
                continue;
            }
            if marker == 0x01 || (0xd0..=0xd7).contains(&marker) {
                i += 2;
                continue;
            }
            let len = be16(b, i + 2)? as usize;
            if (0xc0..=0xcf).contains(&marker) && ![0xc4, 0xc8, 0xcc].contains(&marker) {
                return Some((be16(b, i + 7)?, be16(b, i + 5)?));
            }
            if len < 2 {
                return None;
            }
            i += 2 + len;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_marked_cover_is_found_by_property_meta_or_name() {
        let by_property = r#"<manifest><item id="a" href="x.png" media-type="image/png"/><item id="c" href="img/c.jpg" media-type="image/jpeg" properties="cover-image"/></manifest>"#;
        assert_eq!(cover_href(by_property).as_deref(), Some("img/c.jpg"));
        let by_meta = r#"<metadata><meta name="cover" content="pic"/></metadata><manifest><item id="pic" href="p.png" media-type="image/png"/><item id="z" href="z.png" media-type="image/png"/></manifest>"#;
        assert_eq!(cover_href(by_meta).as_deref(), Some("p.png"));
        let by_name = r#"<manifest><item id="x" href="a.png" media-type="image/png"/><item id="y" href="Cover.png" media-type="image/png"/></manifest>"#;
        assert_eq!(cover_href(by_name).as_deref(), Some("Cover.png"));
        assert_eq!(
            cover_href(
                r#"<manifest><item id="x" href="a.xhtml" media-type="application/xhtml+xml"/></manifest>"#
            ),
            None
        );
    }

    #[test]
    fn a_book_with_a_cover_gives_its_bytes_and_one_without_gives_none() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
        let bytes = cover_bytes(&fixtures.join("scholar.epub")).expect("a cover");
        assert!(bytes.starts_with(b"\x89PNG"));
        assert!(cover_bytes(&fixtures.join("book.epub")).is_none());
    }

    #[test]
    fn picture_sizes_are_read_from_headers_and_unknown_formats_refused() {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend_from_slice(&600u32.to_be_bytes());
        png.extend_from_slice(&900u32.to_be_bytes());
        assert_eq!(image_size(&png), Some((600, 900)));
        let mut huge = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        huge.extend_from_slice(&100_000u32.to_be_bytes());
        huge.extend_from_slice(&100_000u32.to_be_bytes());
        let (w, h) = image_size(&huge).unwrap();
        assert!(w * h > MAX_COVER_PIXELS);
        let jpeg = [
            0xff, 0xd8, 0xff, 0xe0, 0x00, 0x04, 0x00, 0x00, 0xff, 0xc0, 0x00, 0x11, 0x08, 0x03,
            0x84, 0x02, 0x58,
        ];
        assert_eq!(image_size(&jpeg), Some((600, 900)));
        assert_eq!(image_size(b"GIF89a\x58\x02\x84\x03"), Some((600, 900)));
        assert_eq!(image_size(b"II*\0 tiff"), None);
        assert_eq!(image_size(b"<svg/>"), None);
        assert_eq!(image_size(&[0xff, 0xd8, 0xff]), None);
        for header in [
            &png[..],
            &jpeg[..],
            b"GIF89a\x58\x02\x84\x03",
            b"RIFF\0\0\0\0WEBPVP8X",
        ] {
            for n in 0..header.len() {
                let _ = image_size(&header[..n]);
            }
        }
    }
}
