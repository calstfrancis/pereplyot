//! The hamburger popover: hand-built rows, not a `gio::Menu` — house style
//! (root `CLAUDE.md`'s UI design standard), matching Kartoteka/Zerkalo's own hamburgers
//! rather than the earlier `gio::Menu` shortcut this app started with.

use std::cell::RefCell;
use std::rc::Rc;

use glib::variant::ToVariant;
use gtk4::prelude::*;

use crate::ui::Widgets;

/// A flat, left-aligned popover row — same shape as every other Fond app's helper of the
/// same name.
fn popover_button(label: &str) -> gtk4::Button {
    let button = gtk4::Button::new();
    button.add_css_class("flat");
    let lbl = gtk4::Label::new(Some(label));
    lbl.set_xalign(0.0);
    lbl.set_halign(gtk4::Align::Start);
    button.set_child(Some(&lbl));
    button
}

fn popover_separator() -> gtk4::Separator {
    let sep = gtk4::Separator::new(gtk4::Orientation::Horizontal);
    sep.set_margin_top(4);
    sep.set_margin_bottom(4);
    sep
}

/// A row that activates a `win.*` action and closes the popover — the same
/// `activate_row` shape Kartoteka's hamburger uses.
fn activate_row(
    widgets: &Rc<Widgets>,
    rows: &gtk4::Box,
    popover: &gtk4::Popover,
    label: &str,
    action: &str,
) -> gtk4::Button {
    let row = popover_button(label);
    let popover = popover.clone();
    let action = action.to_string();
    let window = widgets.window.clone();
    row.connect_clicked(move |_| {
        popover.popdown();
        gio::prelude::ActionGroupExt::activate_action(
            &window,
            action.strip_prefix("win.").unwrap_or(&action),
            None,
        );
    });
    rows.append(&row);
    row
}

/// A row for a setting that is on or off: the name, and "On" or "Off" beside it, read from the
/// config each time the menu opens so it can't go stale. Bold when on, like the theme rows.
fn switch_row(
    widgets: &Rc<Widgets>,
    rows: &gtk4::Box,
    popover: &gtk4::Popover,
    label: &str,
    action: &str,
    read: fn(&crate::config::Config) -> bool,
) -> gtk4::Button {
    let row = activate_row(widgets, rows, popover, label, action);
    let name = gtk4::Label::new(Some(label));
    name.set_xalign(0.0);
    name.set_hexpand(true);
    let state = gtk4::Label::new(None);
    state.add_css_class("dim-label");
    let line = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    line.append(&name);
    line.append(&state);
    row.set_child(Some(&line));
    let refresh = {
        let (widgets, row, state) = (widgets.clone(), row.clone(), state.clone());
        let label = label.to_string();
        move || {
            let on = read(&widgets.config.borrow());
            state.set_text(if on { "On" } else { "Off" });
            if on {
                row.add_css_class("fond-toggle-active");
            } else {
                row.remove_css_class("fond-toggle-active");
            }
            row.update_property(&[gtk4::accessible::Property::Label(&format!(
                "{label}: {}",
                if on { "on" } else { "off" }
            ))]);
        }
    };
    refresh();
    popover.connect_show(move |_| refresh());
    row
}

pub fn build(widgets: &Rc<Widgets>) -> gtk4::Popover {
    let rows = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    rows.set_margin_top(6);
    rows.set_margin_bottom(6);
    rows.set_margin_start(6);
    rows.set_margin_end(6);
    rows.set_width_request(200);

    let popover = gtk4::Popover::new();
    popover.set_child(Some(&rows));

    activate_row(widgets, &rows, &popover, "Open…", "win.open");
    rows.append(&popover_separator());

    // Theme: three inline rows, not a submenu — state shown by the same
    // `.fond-toggle-active` bold marker Kartoteka's own theme rows use, kept in sync here
    // rather than by rebuilding the popover on every show.
    let current = widgets.config.borrow().theme.clone();
    let theme_buttons: Rc<RefCell<Vec<(String, gtk4::Button)>>> = Rc::new(RefCell::new(Vec::new()));
    for (label, name) in [("System", "system"), ("Light", "light"), ("Dark", "dark")] {
        let row = popover_button(label);
        if name == current {
            row.add_css_class("fond-toggle-active");
        }
        rows.append(&row);
        theme_buttons.borrow_mut().push((name.to_string(), row));
    }
    for (name, row) in theme_buttons.borrow().iter() {
        let popover = popover.clone();
        let name = name.clone();
        let all = theme_buttons.clone();
        let window = widgets.window.clone();
        row.connect_clicked(move |_| {
            popover.popdown();
            gio::prelude::ActionGroupExt::activate_action(
                &window,
                "theme",
                Some(&name.to_variant()),
            );
            for (n, btn) in all.borrow().iter() {
                if *n == name {
                    btn.add_css_class("fond-toggle-active");
                } else {
                    btn.remove_css_class("fond-toggle-active");
                }
            }
        });
    }
    rows.append(&popover_separator());

    activate_row(
        widgets,
        &rows,
        &popover,
        "Highlight labels…",
        "win.highlight-labels",
    );
    let resurface = switch_row(
        widgets,
        &rows,
        &popover,
        "Resurface highlights",
        "win.resurface",
        |c| c.resurface,
    );
    resurface.set_tooltip_text(Some(
        "Show a few highlights from past reading on the Library page, a different few each day",
    ));
    let patterns = switch_row(
        widgets,
        &rows,
        &popover,
        "Textures on highlights",
        "win.patterns",
        |c| c.patterns,
    );
    patterns.set_tooltip_text(Some(
        "Give each of the four colours its own hatching or dots, so they can be told apart without colour",
    ));
    activate_row(
        widgets,
        &rows,
        &popover,
        "OCR languages…",
        "win.ocr-languages",
    );
    activate_row(
        widgets,
        &rows,
        &popover,
        "Markdown notes folder…",
        "win.markdown-notes",
    );
    rows.append(&popover_separator());
    activate_row(
        widgets,
        &rows,
        &popover,
        "Matrix & annotated bibliography…",
        "win.matrix",
    );
    activate_row(widgets, &rows, &popover, "Review…", "win.review");
    rows.append(&popover_separator());
    activate_row(widgets, &rows, &popover, "Backup and sync…", "win.backup");
    activate_row(
        widgets,
        &rows,
        &popover,
        "Earlier versions of notes…",
        "win.note-versions",
    );
    rows.append(&popover_separator());
    activate_row(
        widgets,
        &rows,
        &popover,
        "Open the sample document",
        "win.sample",
    );
    activate_row(widgets, &rows, &popover, "What's new…", "win.whats-new");
    activate_row(widgets, &rows, &popover, "About Pereplyot", "win.about");

    popover
}
