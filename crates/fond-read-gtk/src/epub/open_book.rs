use super::*;

/// Where the unpacked contents of the book with this content hash are kept.
pub(super) fn cache_dir_for(hash: &str) -> PathBuf {
    let hex = hash.split_once(':').map(|(_, h)| h).unwrap_or(hash);
    glib::user_cache_dir()
        .join("pereplyot")
        .join("epub")
        .join(hex)
}

/// Marks a book unpacked by `extract_safely`. Books unpacked by older versions only have
/// `.complete`, and are checked for links once before they are read again.
const SAFE_MARK: &str = ".complete-safe";

/// Whether the book is already unpacked, so opening it needs no slow work.
pub(super) fn is_unpacked(hash: &str) -> bool {
    cache_dir_for(hash).join(SAFE_MARK).exists()
}

/// Open the EPUB and make sure its contents are extracted to the cache (content-addressed by
/// hash, so a repeat open reuses it). Blocking: unpacking a big book takes a while, so this runs
/// off the GTK thread unless the book is already unpacked.
pub(super) fn prepare_book(
    blob: &std::path::Path,
    hash: &str,
) -> Result<(fond_doc::EpubBook, PathBuf), String> {
    let book = fond_doc::open_book(blob).map_err(|e| e.to_string())?;
    let cache_dir = cache_dir_for(hash);
    if !cache_dir.join(SAFE_MARK).exists()
        && cache_dir.join(".complete").exists()
        && !has_links(&cache_dir)
    {
        let _ = std::fs::write(cache_dir.join(SAFE_MARK), b"");
    }
    if !cache_dir.join(SAFE_MARK).exists() {
        check_unpacked_size(blob)?;
        let partial = cache_dir.with_extension("partial");
        let _ = std::fs::remove_dir_all(&partial);
        let _ = std::fs::remove_dir_all(&cache_dir);
        let extracted = std::fs::create_dir_all(&partial)
            .map_err(|e| e.to_string())
            .and_then(|_| extract_safely(blob, &partial, MAX_UNPACKED_BYTES))
            .and_then(|_| std::fs::write(partial.join(".complete"), b"").map_err(|e| e.to_string()))
            .and_then(|_| std::fs::write(partial.join(SAFE_MARK), b"").map_err(|e| e.to_string()))
            .and_then(|_| std::fs::rename(&partial, &cache_dir).map_err(|e| e.to_string()));
        if let Err(e) = extracted {
            let _ = std::fs::remove_dir_all(&partial);
            return Err(e);
        }
    }
    Ok((book, cache_dir))
}

/// Say why a book could not be opened.
pub(super) fn show_open_error(window: &adw::ApplicationWindow, detail: &str) {
    gtk4::AlertDialog::builder()
        .message("Could not open EPUB")
        .detail(detail)
        .build()
        .show(Some(window));
}

/// The most an EPUB may unpack to. Books with many large pictures reach a gigabyte or two; past
/// this it is far likelier to be built to fill the disk than to be read.
const MAX_UNPACKED_BYTES: u64 = 4 * 1024 * 1024 * 1024;

/// More files than any real book has; past this it is built to exhaust the disk's inodes.
const MAX_ENTRIES: usize = 100_000;

const TOO_BIG: &str = "This EPUB would unpack to more than 4 GB, so it was not opened.";

/// Unpack `blob` into `dest`, keeping only plain files whose names stay inside `dest`, and
/// counting the bytes actually written, because a zip's stated sizes can lie. Links are
/// skipped: one inside the book could otherwise point the reader at any file on the computer.
pub(crate) fn extract_safely(
    blob: &std::path::Path,
    dest: &std::path::Path,
    max_bytes: u64,
) -> Result<(), String> {
    use std::io::Read;
    let file = std::fs::File::open(blob).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(std::io::BufReader::new(file))
        .map_err(|e| format!("EPUB error: {e}"))?;
    if archive.len() > MAX_ENTRIES {
        return Err("This EPUB holds too many files, so it was not opened.".to_string());
    }
    let mut left = max_bytes;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("EPUB error: {e}"))?;
        let Some(name) = entry.enclosed_name() else {
            continue;
        };
        let path = dest.join(name);
        if entry.is_dir() {
            std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
            continue;
        }
        if entry.is_symlink() {
            continue;
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut out = std::fs::File::create(&path).map_err(|e| e.to_string())?;
        let written = std::io::copy(&mut (&mut entry).take(left.saturating_add(1)), &mut out)
            .map_err(|e| format!("EPUB error: {e}"))?;
        if written > left {
            return Err(TOO_BIG.to_string());
        }
        left -= written;
    }
    Ok(())
}

/// Whether an unpacked book holds any symbolic link, which only an older unpacker could have made.
fn has_links(dir: &std::path::Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return true;
    };
    entries.flatten().any(|e| match e.file_type() {
        Ok(t) if t.is_symlink() => true,
        Ok(t) if t.is_dir() => has_links(&e.path()),
        Ok(_) => false,
        Err(_) => true,
    })
}

pub(crate) fn check_unpacked_size(blob: &std::path::Path) -> Result<(), String> {
    check_unpacked_size_within(blob, MAX_UNPACKED_BYTES)
}

fn check_unpacked_size_within(blob: &std::path::Path, max: u64) -> Result<(), String> {
    let file = std::fs::File::open(blob).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("EPUB error: {e}"))?;
    let mut total = 0u64;
    for i in 0..archive.len() {
        let Ok(entry) = archive.by_index_raw(i) else {
            continue;
        };
        total = total.saturating_add(entry.size());
        if total > max {
            return Err(TOO_BIG.to_string());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    #[test]
    fn a_book_that_unpacks_to_a_normal_size_passes_and_a_bomb_does_not() {
        let dir = std::env::temp_dir().join(format!("pp-zip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let make = |name: &str, mib: usize| {
            let path = dir.join(name);
            let mut z = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated)
                .large_file(true);
            z.start_file("a.bin", opts).unwrap();
            let chunk = vec![0u8; 1024 * 1024];
            for _ in 0..mib {
                z.write_all(&chunk).unwrap();
            }
            z.finish().unwrap();
            path
        };
        let limit = 8 * 1024 * 1024;
        assert!(super::check_unpacked_size_within(&make("ok.zip", 5), limit).is_ok());
        assert!(super::check_unpacked_size_within(&make("bomb.zip", 40), limit).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("pp-safe-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn unpacking_keeps_plain_files_inside_the_folder_and_skips_links_and_escapes() {
        let dir = scratch("escape");
        let path = dir.join("evil.epub");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        z.start_file("OEBPS/ch1.xhtml", opts).unwrap();
        z.write_all(b"<p>hi</p>").unwrap();
        z.start_file("../outside.txt", opts).unwrap();
        z.write_all(b"escaped").unwrap();
        z.start_file("/abs.txt", opts).unwrap();
        z.write_all(b"absolute").unwrap();
        z.add_symlink("OEBPS/secret.xhtml", "/etc/passwd", opts)
            .unwrap();
        z.finish().unwrap();
        let out = dir.join("out");
        std::fs::create_dir_all(&out).unwrap();
        super::extract_safely(&path, &out, 1 << 20).unwrap();
        assert_eq!(
            std::fs::read_to_string(out.join("OEBPS/ch1.xhtml")).unwrap(),
            "<p>hi</p>"
        );
        assert!(!dir.join("outside.txt").exists());
        assert!(std::fs::symlink_metadata(out.join("OEBPS/secret.xhtml")).is_err());
        assert!(!super::has_links(&out));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unpacking_stops_at_the_limit_even_when_the_zip_understates_its_size() {
        let dir = scratch("bomb");
        let path = dir.join("bomb.epub");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        z.start_file("a.bin", opts).unwrap();
        z.write_all(&vec![0u8; 3 * 1024 * 1024]).unwrap();
        z.finish().unwrap();
        let honest = std::fs::read(&path).unwrap();
        let mut lying = honest.clone();
        let claimed = 10u32.to_le_bytes();
        for (sig, at) in [(&b"PK\x03\x04"[..], 22), (&b"PK\x01\x02"[..], 24)] {
            let i = lying.windows(4).position(|w| w == sig).unwrap();
            lying[i + at..i + at + 4].copy_from_slice(&claimed);
        }
        let lying_path = dir.join("lying.epub");
        std::fs::write(&lying_path, &lying).unwrap();
        assert!(super::check_unpacked_size_within(&lying_path, 1024 * 1024).is_ok());
        let limit = 1024 * 1024;
        for (name, zip) in [("honest", &path), ("lying", &lying_path)] {
            let out = dir.join(name);
            std::fs::create_dir_all(&out).unwrap();
            let result = super::extract_safely(zip, &out, limit);
            let written = std::fs::metadata(out.join("a.bin")).map_or(0, |m| m.len());
            assert!(written <= limit + 1, "{name}: wrote {written} bytes");
            if name == "honest" {
                assert!(result.is_err());
            }
        }
        let out = dir.join("roomy");
        std::fs::create_dir_all(&out).unwrap();
        assert!(super::extract_safely(&path, &out, 4 * 1024 * 1024).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_older_unpacked_book_with_a_link_in_it_is_found() {
        let dir = scratch("links");
        std::fs::create_dir_all(dir.join("a/b")).unwrap();
        std::fs::write(dir.join("a/b/c.xhtml"), b"").unwrap();
        assert!(!super::has_links(&dir));
        std::os::unix::fs::symlink("/etc/passwd", dir.join("a/b/d.xhtml")).unwrap();
        assert!(super::has_links(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

thread_local! {
    static OPENING: RefCell<std::collections::HashSet<String>> = RefCell::new(Default::default());
}

/// Note that the book with this hash is being unpacked; false if it already is, so a second
/// click does not start a second reader on the same book.
pub(super) fn begin_opening(hash: &str) -> bool {
    OPENING.with(|s| s.borrow_mut().insert(hash.to_string()))
}

pub(super) fn end_opening(hash: &str) {
    OPENING.with(|s| {
        s.borrow_mut().remove(hash);
    });
}
