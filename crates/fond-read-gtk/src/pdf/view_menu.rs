//! The header's View menu: how the pages are laid out and shown. Each row drives the control that
//! already does the job (the layout toggles, fit buttons, rotate, split), so keys and Ctrl+K act
//! on the same state.

use super::*;
use crate::typography::ReadingTheme;

fn heading(rows: &gtk4::Box, text: &str) {
    let label = gtk4::Label::new(Some(text));
    label.add_css_class("dim-label");
    label.add_css_class("caption-heading");
    label.set_xalign(0.0);
    label.set_margin_start(6);
    label.set_margin_top(4);
    rows.append(&label);
}

fn radio(
    rows: &gtk4::Box,
    popover: &gtk4::Popover,
    group: Option<&gtk4::CheckButton>,
    label: &str,
    active: bool,
    run: impl Fn() + 'static,
) -> gtk4::CheckButton {
    let check = gtk4::CheckButton::with_label(label);
    check.set_group(group);
    check.set_active(active);
    check.set_margin_start(4);
    let popover = popover.clone();
    check.connect_toggled(move |c| {
        if c.is_active() {
            popover.popdown();
            run();
        }
    });
    rows.append(&check);
    check
}

fn row(
    rows: &gtk4::Box,
    popover: &gtk4::Popover,
    label: &str,
    sensitive: bool,
    run: impl Fn() + 'static,
) -> gtk4::Button {
    let button = popover_button(label, false);
    button.set_sensitive(sensitive);
    let popover = popover.clone();
    button.connect_clicked(move |_| {
        popover.popdown();
        run();
    });
    rows.append(&button);
    button
}

fn separator(rows: &gtk4::Box) {
    let sep = gtk4::Separator::new(Orientation::Horizontal);
    sep.set_margin_top(4);
    sep.set_margin_bottom(4);
    rows.append(&sep);
}

fn fill(ui: &PdfUi, rows: &gtk4::Box, popover: &gtk4::Popover) {
    while let Some(child) = rows.first_child() {
        rows.remove(&child);
    }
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
    heading(rows, "Page colours");
    let theme = crate::typography::shared().get().theme;
    let mut group: Option<gtk4::CheckButton> = None;
    for (label, choice) in [
        ("Normal", ReadingTheme::Light),
        ("Dark", ReadingTheme::Dark),
        ("Sepia", ReadingTheme::Sepia),
    ] {
        let check = radio(
            rows,
            popover,
            group.as_ref(),
            label,
            theme == choice,
            move || {
                crate::typography::shared().update(|t| t.theme = choice);
            },
        );
        group.get_or_insert(check);
    }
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
    heading(rows, "Panels");
    for p in crate::posture::Posture::ALL {
        let (notes, notebook, sidebar) = (
            ui.notes_toggle.clone(),
            ui.notebook_toggle.clone(),
            ui.sidebar_toggle.clone(),
        );
        let label = match p {
            crate::posture::Posture::Read => "Just the page",
            crate::posture::Posture::Study => "Page and notes",
            crate::posture::Posture::Synthesise => "Page, notes and notebook",
        };
        row(rows, popover, label, true, move || {
            let (n, b) = p.panes();
            if p == crate::posture::Posture::Read {
                sidebar.set_active(false);
            }
            notes.set_active(n);
            notebook.set_active(b);
        });
    }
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
    let window = ui.reader_window.clone();
    let fullscreen = if window.get().is_fullscreen() {
        "Leave fullscreen (F11)"
    } else {
        "Fullscreen (F11)"
    };
    row(rows, popover, fullscreen, true, move || {
        crate::reader_host::toggle_fullscreen(&window.get())
    });
}

/// The header's View ▾ button.
pub(super) fn build_view_menu(ui: &PdfUi) -> gtk4::MenuButton {
    let button = gtk4::MenuButton::new();
    button.set_label("View");
    button.set_always_show_arrow(true);
    button.add_css_class("flat");
    button.set_tooltip_text(Some(
        "Page layout, zoom, page colours, panels, split view, fullscreen",
    ));
    let rows = gtk4::Box::new(Orientation::Vertical, 2);
    rows.set_margin_top(6);
    rows.set_margin_bottom(6);
    rows.set_margin_start(6);
    rows.set_margin_end(6);
    let popover = gtk4::Popover::new();
    popover.set_child(Some(&rows));
    let ui = ui.clone();
    popover.connect_show(move |p| fill(&ui, &rows, p));
    button.set_popover(Some(&popover));
    button
}
