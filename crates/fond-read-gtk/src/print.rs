//! Printing goes through the Fond suite's print window (`fond-print`). This is the reader's side
//! of it: pages rendered with PDFium, the reader's settings folder, its texture setting, and a
//! toast once a job is sent.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gtk4::glib;

pub use fond_print::{
    Chapter, MarkStyle, NoteItem, PageMark, Pages, Pattern, Request, Section, Selection,
};

/// A PDF's pages, rendered with PDFium for the print window.
pub struct Pdfium(pub PathBuf);

impl fond_print::PageSource for Pdfium {
    fn render(&self, page: u32, px_per_pt: f64) -> Option<fond_print::Rendered> {
        let (clip, pt_w, pt_h) = crate::clip::render_page(&self.0, page, px_per_pt)?;
        Some(fond_print::Rendered {
            rgba: clip.rgba,
            width: clip.width,
            height: clip.height,
            pt: (pt_w, pt_h),
        })
    }
}

/// The PDF at `path` as pages the print window can print, with no marks or sections yet.
pub fn pdf_pages(path: &Path, current: u32, count: u32) -> Pages {
    Pages {
        path: path.to_path_buf(),
        source: Arc::new(Pdfium(path.to_path_buf())),
        current,
        count,
        labels: Vec::new(),
        sections: Vec::new(),
        marks: Vec::new(),
        paper: None,
    }
}

/// A print request kept in the reader's own settings, following its textures setting, and
/// saying in the reader's window when a job has gone to the printer.
pub fn request(title: impl Into<String>) -> Request {
    let mut request = Request::new(title, glib::user_config_dir().join("pereplyot"));
    request.textures = crate::palette::patterns_on();
    request.on_sent = Some(std::rc::Rc::new(|message: &str| {
        crate::reader_host::toast_in_readers(message);
    }));
    request
}

/// A file for a chapter laid out for printing; the print window removes it when it closes.
pub fn spool_path() -> PathBuf {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = glib::user_cache_dir().join("pereplyot").join("print");
    let _ = std::fs::create_dir_all(&dir);
    dir.join(format!(
        "chapter-{}-{}.pdf",
        std::process::id(),
        N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ))
}

pub fn show(parent: &impl gtk4::prelude::IsA<gtk4::Window>, request: Request) {
    fond_print::show(parent, request);
}
