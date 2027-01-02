//! Library-card thumbnails: a page-1 PDFium render (or an EPUB's cover), cached as a PNG under the user cache
//! directory keyed by content hash (so the cache never goes stale).

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, Once};

use gtk4::prelude::*;
use gtk4::{gdk, glib};
use pdfium_render::prelude::{PdfRenderConfig, Pixels};

use fond_read_gtk::history::DocKind;

/// Render width for a card `card_px` wide: twice that for hi-dpi, snapped to a few buckets so
/// dragging the size slider doesn't fill the cache with one file per pixel.
pub fn bucket_width(card_px: u32) -> u32 {
    [160, 240, 360, 560]
        .into_iter()
        .find(|b| *b >= card_px * 2)
        .unwrap_or(560)
}

fn cache_path(hash: &str, width: u32) -> std::path::PathBuf {
    glib::user_cache_dir()
        .join("pereplyot")
        .join("thumbs")
        .join(format!("{hash}-{width}.png"))
}

/// One job for the thumbnail worker: a document's cover, decoded and ready to show.
struct Job {
    kind: DocKind,
    path: PathBuf,
    hash: String,
    width: u32,
    reply: futures_channel::oneshot::Sender<Option<gdk::Texture>>,
}

static QUEUE: Mutex<VecDeque<Job>> = Mutex::new(VecDeque::new());
static WAKE: Condvar = Condvar::new();
static WORKER: Once = Once::new();

/// The cover for a card `card_px` wide: read from the cache, or made and cached first. `None` if
/// none could be made. Covers are worked through one at a time on a thread of their own, in the
/// order asked for, so a big Library never ties up the worker pool that opening a document uses,
/// and no picture is decoded on the GTK thread.
pub async fn cover(kind: DocKind, path: &Path, hash: &str, card_px: u32) -> Option<gdk::Texture> {
    let (reply, answer) = futures_channel::oneshot::channel();
    QUEUE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push_back(Job {
            kind,
            path: path.to_path_buf(),
            hash: hash.to_string(),
            width: bucket_width(card_px),
            reply,
        });
    WAKE.notify_one();
    WORKER.call_once(|| {
        let _ = std::thread::Builder::new()
            .name("pereplyot-covers".into())
            .spawn(work);
    });
    answer.await.ok().flatten()
}

fn work() {
    fond_read_gtk::background::mark_thread_background();
    loop {
        let job = {
            let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if let Some(job) = queue.pop_front() {
                    break job;
                }
                queue = WAKE.wait(queue).unwrap_or_else(|e| e.into_inner());
            }
        };
        // A card that was thrown away (the Library redrawn) no longer wants its cover.
        if job.reply.is_canceled() {
            continue;
        }
        let texture = if ensure_cached(job.kind, &job.path, &job.hash, job.width) {
            gdk::Texture::from_filename(cache_path(&job.hash, job.width)).ok()
        } else {
            None
        };
        let _ = job.reply.send(texture);
    }
}

/// Make sure a thumbnail `width` pixels wide is cached for `path`: a render of a PDF's first page,
/// or an EPUB's cover picture. Blocking. False if none could be made (an unreadable file, or a
/// book with no cover); a document that read fine but has nothing to show is remembered, so it is
/// not worked through again each time the library is drawn.
fn ensure_cached(kind: DocKind, path: &Path, hash: &str, width: u32) -> bool {
    let cached = cache_path(hash, width);
    if cached.is_file() {
        return true;
    }
    let none = cached.with_extension("none");
    if none.is_file() {
        return false;
    }
    let span = fond_read_gtk::perf::span(|| format!("thumbnail {}", path.display()));
    let rendered = render_uncached(kind, path, width);
    drop(span);
    if let Some(texture) = rendered {
        if let Some(dir) = cached.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        return texture.save_to_png(&cached).is_ok();
    }
    if path.is_file() {
        if let Some(dir) = none.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&none, b"");
    }
    false
}

fn render_uncached(kind: DocKind, path: &Path, width: u32) -> Option<gdk::Texture> {
    match kind {
        DocKind::Pdf => {
            // Read from the file as PDFium needs it, not loaded whole: a 500 MB scan's first
            // page is a few megabytes of it.
            let pdfium = fond_read_gtk::pdfium::get().ok()?;
            let doc = pdfium.load_pdf_from_file(path, None).ok()?;
            let page = doc.pages().get(0).ok()?;
            let bitmap = page
                .render_with_config(
                    &PdfRenderConfig::new()
                        .set_target_width(width.max(1) as Pixels)
                        .set_maximum_height((width.max(1) * 4) as Pixels),
                )
                .ok()?;
            let (w, h) = (bitmap.width(), bitmap.height());
            let data = glib::Bytes::from_owned(bitmap.as_rgba_bytes());
            let texture =
                gdk::MemoryTexture::new(w, h, gdk::MemoryFormat::R8g8b8a8, &data, (w * 4) as usize);
            Some(texture.upcast())
        }
        DocKind::Epub => {
            let bytes = fond_read_gtk::epub_cover::cover_bytes(path)?;
            gdk::Texture::from_bytes(&glib::Bytes::from_owned(bytes)).ok()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tall_pdf(path: &Path, width: u32) {
        let page = format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} 14400] >>");
        let objs = [
            "<< /Type /Catalog /Pages 2 0 R >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            page.as_str(),
        ];
        let mut out = b"%PDF-1.4\n".to_vec();
        let mut offsets = Vec::new();
        for (i, o) in objs.iter().enumerate() {
            offsets.push(out.len());
            out.extend(format!("{} 0 obj\n{o}\nendobj\n", i + 1).bytes());
        }
        let xref = out.len();
        out.extend(b"xref\n0 4\n0000000000 65535 f \n");
        for o in offsets {
            out.extend(format!("{o:010} 00000 n \n").bytes());
        }
        out.extend(
            format!("trailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").bytes(),
        );
        std::fs::write(path, out).unwrap();
    }

    #[test]
    fn a_page_of_any_shape_gives_a_thumbnail_of_sane_size() {
        if fond_read_gtk::pdfium::get().is_err() {
            return;
        }
        let path = std::env::temp_dir().join(format!("pp-tall-{}.pdf", std::process::id()));
        tall_pdf(&path, 100);
        let texture = render_uncached(DocKind::Pdf, &path, 560).expect("a thumbnail");
        assert!(texture.height() <= 560 * 4, "height {}", texture.height());
        tall_pdf(&path, 1);
        if let Some(texture) = render_uncached(DocKind::Pdf, &path, 560) {
            assert!(texture.height() <= 560 * 4, "height {}", texture.height());
        }
        let _ = std::fs::remove_file(&path);
    }
}
