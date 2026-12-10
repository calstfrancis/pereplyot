//! The EPUB's View menu: scrolling or pages, text size, page colours, panels, fullscreen — the
//! PDF's View menu, less what only a fixed page has.

use super::*;
use crate::view_menu::{
    fullscreen, heading, menu_button, page_colours, panels, radio, row, separator,
};

fn fill(ui: &EpubUi, rows: &gtk4::Box, popover: &gtk4::Popover) {
    heading(rows, "Page layout");
    let paged = ui.paged_toggle.clone();
    let scrolling = radio(rows, popover, None, "Scrolling", !paged.is_active(), {
        let paged = paged.clone();
        move || paged.set_active(false)
    });
    radio(
        rows,
        popover,
        Some(&scrolling),
        "Pages (two columns on a wide window)",
        paged.is_active(),
        move || paged.set_active(true),
    );

    separator(rows);
    let size = crate::typography::shared().get().size;
    heading(rows, &format!("Text size · {:.0}%", size * 100.0));
    let smaller = ui.zoom_out_button.clone();
    row(rows, popover, "Smaller text (Ctrl+−)", true, move || {
        smaller.emit_clicked()
    });
    let larger = ui.zoom_in_button.clone();
    row(rows, popover, "Larger text (Ctrl++)", true, move || {
        larger.emit_clicked()
    });

    separator(rows);
    page_colours(rows, popover);

    separator(rows);
    panels(
        rows,
        popover,
        &ui.notes_toggle,
        &ui.notebook_toggle,
        &ui.sidebar_toggle,
    );

    separator(rows);
    fullscreen(rows, popover, &ui.reader_tab.window_handle());
}

/// The header's View ▾ button.
pub(super) fn build_view_menu(ui: &EpubUi) -> gtk4::MenuButton {
    let ui = ui.clone();
    menu_button(
        "Scrolling or pages, text size, page colours, panels, fullscreen",
        move |rows, popover| fill(&ui, rows, popover),
    )
}
