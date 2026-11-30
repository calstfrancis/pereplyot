use super::*;

/// Refresh the page-number entry/label/prev-next sensitivity for `page` (0-based) — shared
/// by the paged view's `render()` and continuous mode's scroll-position tracker, so the two
/// can't disagree about how the current page is displayed. The entry holds the printed number;
/// the counter beside it gives the file's own count in brackets where that differs — "iv",
/// "(4 of 320)" — and "of 320 · 1%" where it doesn't. The bracketed form leaves the percentage
/// to the tooltip, so the status bar is no wider than before (it sits at the window's width).
#[allow(clippy::too_many_arguments)]
pub(super) fn update_page_display(
    page_entry: &gtk4::Entry,
    page_of_label: &gtk4::Label,
    prev: &gtk4::Button,
    next: &gtk4::Button,
    bookmark_button: &gtk4::Button,
    page: u16,
    count: u16,
    page_labels: &[Option<String>],
    bookmarks: &[u32],
) {
    let file = page as u32 + 1;
    let printed = crate::page_numbers::label(page_labels, file);
    page_entry.set_text(&printed);
    let percent = if count > 0 {
        (file * 100 / count as u32).min(100)
    } else {
        0
    };
    let differs = printed != file.to_string();
    page_of_label.set_text(&if differs {
        format!("({file} of {count})")
    } else {
        format!("of {count} · {percent}%")
    });
    let tip = if differs {
        format!(
            "Printed page {printed} — page {file} of {count} in the file, {percent}% through.\n\
             Type a printed number, or a file page in brackets: ({file})"
        )
    } else {
        format!("Page {file} of {count}, {percent}% through. Type a page number and press Enter")
    };
    page_entry.set_tooltip_text(Some(&tip));
    page_of_label.set_tooltip_text(Some(&format!(
        "{tip}\nClick to set the page numbers printed in this document"
    )));
    prev.set_sensitive(page > 0);
    next.set_sensitive(page + 1 < count);
    update_bookmark_button(bookmark_button, bookmarks.contains(&file));
}

/// Resolve typed text in the page-number entry to a 0-based page index — a printed number, or a
/// file page in brackets (see `crate::page_numbers::find`).
pub(super) fn find_page_by_label(
    page_labels: &[Option<String>],
    count: u16,
    text: &str,
) -> Option<u16> {
    crate::page_numbers::find(page_labels, count as u32, text).map(|p| (p - 1) as u16)
}
