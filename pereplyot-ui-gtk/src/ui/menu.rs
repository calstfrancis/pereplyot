//! The hamburger popover: hand-built rows, not a `gio::Menu` — house style
//! (root `CLAUDE.md`'s UI design standard), matching Kartoteka/Zerkalo's own hamburgers
//! rather than the earlier `gio::Menu` shortcut this app started with. Actions only: every
//! setting lives in Preferences.

use std::rc::Rc;

use gtk4::prelude::*;

use crate::ui::Widgets;

/// A flat row: the label flush left and, when there is one, its shortcut dimmed on the right —
/// the same shape as Zerkalo's `make_menu_item`.
fn popover_button(label: &str, shortcut: &str) -> gtk4::Button {
    let button = gtk4::Button::new();
    button.add_css_class("flat");
    let line = gtk4::Box::new(gtk4::Orientation::Horizontal, 24);
    let lbl = gtk4::Label::new(Some(label));
    lbl.set_xalign(0.0);
    lbl.set_hexpand(true);
    line.append(&lbl);
    if !shortcut.is_empty() {
        let keys = gtk4::Label::new(Some(shortcut));
        keys.add_css_class("dim-label");
        keys.add_css_class("caption");
        line.append(&keys);
    }
    button.set_child(Some(&line));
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
    shortcut: &str,
    action: &str,
) {
    let row = popover_button(label, shortcut);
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
}

pub fn build(widgets: &Rc<Widgets>) -> gtk4::Popover {
    let rows = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    rows.set_margin_top(6);
    rows.set_margin_bottom(6);
    rows.set_margin_start(6);
    rows.set_margin_end(6);
    rows.set_width_request(220);

    let popover = gtk4::Popover::new();
    popover.set_child(Some(&rows));

    let groups: [&[(&str, &str, &str)]; 5] = [
        &[("Open…", "Ctrl+O", "win.open")],
        &[("Preferences…", "Ctrl+,", "win.preferences")],
        &[
            ("Matrix & annotated bibliography…", "", "win.matrix"),
            ("Review…", "", "win.review"),
        ],
        &[
            ("Backup and sync…", "", "win.backup"),
            ("Earlier versions of notes…", "", "win.note-versions"),
        ],
        &[
            ("Open the sample document", "", "win.sample"),
            ("Keyboard shortcuts", "Ctrl+?", "win.shortcuts"),
            ("What's new…", "", "win.whats-new"),
            ("About Pereplyot", "", "win.about"),
        ],
    ];
    for (i, group) in groups.iter().enumerate() {
        if i > 0 {
            rows.append(&popover_separator());
        }
        for (label, shortcut, action) in group.iter() {
            activate_row(widgets, &rows, &popover, label, shortcut, action);
        }
    }
    popover
}
