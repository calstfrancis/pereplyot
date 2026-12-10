//! Rows both readers' View menus share: page colours, panel layouts, fullscreen, and the
//! menu button itself, which rebuilds its rows each time it opens so they show the current state.

use gtk4::prelude::*;
use gtk4::Orientation;

use crate::popover_button;
use crate::typography::ReadingTheme;

pub(crate) fn heading(rows: &gtk4::Box, text: &str) {
    let label = gtk4::Label::new(Some(text));
    label.add_css_class("dim-label");
    label.add_css_class("caption-heading");
    label.set_xalign(0.0);
    label.set_margin_start(6);
    label.set_margin_top(4);
    rows.append(&label);
}

pub(crate) fn radio(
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

pub(crate) fn row(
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

pub(crate) fn separator(rows: &gtk4::Box) {
    let sep = gtk4::Separator::new(Orientation::Horizontal);
    sep.set_margin_top(4);
    sep.set_margin_bottom(4);
    rows.append(&sep);
}

/// Normal, Dark and Sepia: the shared reading theme both readers draw pages in.
pub(crate) fn page_colours(rows: &gtk4::Box, popover: &gtk4::Popover) {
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
}

/// The three panel layouts, in plain words (the posture names stay in Ctrl+K).
pub(crate) fn panels(
    rows: &gtk4::Box,
    popover: &gtk4::Popover,
    notes: &gtk4::ToggleButton,
    notebook: &gtk4::ToggleButton,
    sidebar: &gtk4::ToggleButton,
) {
    heading(rows, "Panels");
    for p in crate::posture::Posture::ALL {
        let (notes, notebook, sidebar) = (notes.clone(), notebook.clone(), sidebar.clone());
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
}

pub(crate) fn fullscreen(
    rows: &gtk4::Box,
    popover: &gtk4::Popover,
    window: &crate::reader_host::HostWindow,
) {
    let window = window.clone();
    let label = if window.get().is_fullscreen() {
        "Leave fullscreen (F11)"
    } else {
        "Fullscreen (F11)"
    };
    row(rows, popover, label, true, move || {
        crate::reader_host::toggle_fullscreen(&window.get())
    });
}

/// The header's View ▾ button; `fill` adds the rows to the emptied box each time it opens.
pub(crate) fn menu_button(
    tooltip: &str,
    fill: impl Fn(&gtk4::Box, &gtk4::Popover) + 'static,
) -> gtk4::MenuButton {
    let button = gtk4::MenuButton::new();
    button.set_label("View");
    button.set_always_show_arrow(true);
    button.add_css_class("flat");
    button.set_tooltip_text(Some(tooltip));
    let rows = gtk4::Box::new(Orientation::Vertical, 2);
    rows.set_margin_top(6);
    rows.set_margin_bottom(6);
    rows.set_margin_start(6);
    rows.set_margin_end(6);
    let popover = gtk4::Popover::new();
    popover.set_child(Some(&rows));
    popover.connect_show(move |p| {
        while let Some(child) = rows.first_child() {
            rows.remove(&child);
        }
        fill(&rows, p);
    });
    button.set_popover(Some(&popover));
    button
}
