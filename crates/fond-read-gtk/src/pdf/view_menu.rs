//! The header's View menu: how the pages are laid out and shown. Each row drives the control that
//! already does the job (the layout toggles, fit buttons, rotate, split), so keys and Ctrl+K act
//! on the same state.

use super::*;
use crate::view_menu::{
    fullscreen, heading, menu_button, page_colours, panels, radio, row, separator,
};

fn fill(ui: &PdfUi, rows: &gtk4::Box, popover: &gtk4::Popover) {
    let (text, two, continuous) = (
        ui.text_toggle.clone(),
        ui.two_page_toggle.clone(),
        ui.continuous_toggle.clone(),
    );
    let current = if text.is_active() {
        3
    } else if two.is_active() {
        2
    } else if continuous.is_active() {
        1
    } else {
        0
    };
    heading(rows, "Page layout");
    let layouts: [(&str, bool, bool, bool); 4] = [
        ("Single page", false, false, false),
        ("Continuous", true, false, false),
        ("Two pages", false, true, false),
        ("Reading (T)", false, false, true),
    ];
    let mut group: Option<gtk4::CheckButton> = None;
    for (i, (label, want_continuous, want_two, want_text)) in layouts.into_iter().enumerate() {
        let (text, two, continuous) = (text.clone(), two.clone(), continuous.clone());
        let check = radio(
            rows,
            popover,
            group.as_ref(),
            label,
            i == current,
            move || {
                if want_text {
                    text.set_active(true);
                    return;
                }
                text.set_active(false);
                if want_two {
                    two.set_active(true);
                } else if want_continuous {
                    continuous.set_active(true);
                } else {
                    two.set_active(false);
                    continuous.set_active(false);
                }
            },
        );
        group.get_or_insert(check);
    }

    separator(rows);
    heading(rows, "Zoom");
    let fit_width = ui.zoom_fit_width.clone();
    row(rows, popover, "Fit width (Ctrl+0)", true, move || {
        fit_width.emit_clicked()
    });
    let fit_page = ui.zoom_fit_page.clone();
    row(rows, popover, "Fit page", true, move || {
        fit_page.emit_clicked()
    });

    separator(rows);
    page_colours(rows, popover);
    let rotate = ui.rotate_button.clone();
    let sensitive = rotate.is_sensitive() && !text.is_active();
    let tip = if text.is_active() {
        Some("Leave Reading to rotate".into())
    } else {
        rotate.tooltip_text()
    };
    row(rows, popover, "Rotate page 90°", sensitive, move || {
        rotate.emit_clicked()
    })
    .set_tooltip_text(tip.as_deref());

    separator(rows);
    panels(
        rows,
        popover,
        &ui.notes_toggle,
        &ui.notebook_toggle,
        &ui.sidebar_toggle,
    );
    let side = ui.split_side_button.clone();
    row(
        rows,
        popover,
        "Split view: side by side",
        side.is_sensitive(),
        move || side.emit_clicked(),
    );
    let stack = ui.split_stack_button.clone();
    row(
        rows,
        popover,
        "Split view: top and bottom",
        stack.is_sensitive(),
        move || stack.emit_clicked(),
    );

    separator(rows);
    fullscreen(rows, popover, &ui.reader_window);
}

/// The header's View ▾ button.
pub(super) fn build_view_menu(ui: &PdfUi) -> gtk4::MenuButton {
    let ui = ui.clone();
    menu_button(
        "Page layout, zoom, page colours, panels, split view, fullscreen",
        move |rows, popover| fill(&ui, rows, popover),
    )
}
