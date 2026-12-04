use super::scan_thread::{self, Scan};
use super::*;

/// Start the background scan of every page's size and label, and apply it when it lands: real
/// page sizes replace the stand-in layout (rebuilding the scroll view only if some page really
/// differs), and printed page labels appear.
pub(super) fn install_scan(ui: &PdfUi) {
    let PdfUi {
        host,
        reader,
        render,
        rebuild_notes,
        continuous_toggle,
        continuous_box,
        continuous_scroll,
        reader_window,
        ..
    } = ui.clone();
    let path = reader.borrow().path.clone();
    scan_thread::spawn(
        path,
        Rc::new(move |scan: Scan| {
            let (layout_changed, native_labels) = {
                let mut r = reader.borrow_mut();
                let assumed = r.display_size(r.layout_page);
                let mut changed = false;
                for (index, geom) in scan.geoms.iter().enumerate() {
                    if let Some(g) = geom {
                        changed |= g.display_size() != assumed;
                    }
                    r.page_geoms.borrow_mut().insert(index as u16, *geom);
                }
                r.scanned = true;
                let native = scan.labels.iter().any(|l| l.is_some());
                if native {
                    let count = r.count;
                    r.page_labels = crate::page_numbers::resolve(
                        &scan.labels,
                        host.page_label_override(),
                        count,
                    );
                    r.native_labels = scan.labels;
                    r.labels_read = scan.labels_read;
                }
                (changed, native)
            };
            crate::perf::mark_rss("document scan applied");
            render();
            if native_labels {
                rebuild_notes();
            }
            if layout_changed && continuous_toggle.is_active() {
                rebuild_keeping_place(
                    &host,
                    &reader,
                    &continuous_box,
                    &continuous_scroll,
                    &reader_window,
                );
            }
        }),
    );
}
