//! Every reader key in one table: the Keyboard shortcuts window lists it, and the Ctrl+K palettes
//! take their key hints from the same constants, so the two cannot disagree.

use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reader {
    Both,
    Pdf,
    Epub,
}

#[derive(Clone, Copy, Debug)]
pub struct Shortcut {
    pub keys: &'static str,
    pub what: &'static str,
    pub reader: Reader,
}

const fn both(keys: &'static str, what: &'static str) -> Shortcut {
    Shortcut {
        keys,
        what,
        reader: Reader::Both,
    }
}

const fn pdf(keys: &'static str, what: &'static str) -> Shortcut {
    Shortcut {
        keys,
        what,
        reader: Reader::Pdf,
    }
}

const fn epub(keys: &'static str, what: &'static str) -> Shortcut {
    Shortcut {
        keys,
        what,
        reader: Reader::Epub,
    }
}

pub const PALETTE: Shortcut = both("Ctrl+K", "Find a command, heading, note or page");
pub const SHORTCUTS: Shortcut = both("Ctrl+?", "Keyboard shortcuts");
pub const FIND: Shortcut = both("Ctrl+F", "Search the text");
pub const CITE: Shortcut = both("Ctrl+Shift+C", "Cite this document");
pub const PRINT: Shortcut = both("Ctrl+P", "Print");
pub const UNDO: Shortcut = both("Ctrl+Z", "Undo");
pub const REDO: Shortcut = both("Ctrl+Shift+Z", "Redo");
pub const PANELS: Shortcut = both("F6 / Shift+F6", "Move to the next or previous panel");
pub const FULLSCREEN: Shortcut = both("F11", "Fullscreen");
pub const CLOSE_TAB: Shortcut = both("Ctrl+W", "Close this tab");

pub const PDF_PAGES: Shortcut = pdf("← → / Space / Page Up, Page Down", "Previous or next page");
pub const PDF_ENDS: Shortcut = pdf("Home / End", "First or last page");
pub const EPUB_CHAPTERS: Shortcut = epub("← →", "Previous or next chapter (when scrolling)");
pub const EPUB_PAGES: Shortcut = epub("← → / Space, Shift+Space", "Turn the page (in Pages)");
pub const BACK: Shortcut = pdf("Alt+←", "Back after following a link");
pub const FORWARD: Shortcut = pdf("Alt+→", "Forward again");
pub const BOOKMARK: Shortcut = both("B", "Bookmark this page or chapter");

pub const READING: Shortcut = pdf("T", "Reading view (the text, reflowed)");
pub const NOTEBOOK: Shortcut = both("N", "Notebook");
pub const ZOOM_IN: Shortcut = pdf("Ctrl++", "Zoom in");
pub const ZOOM_OUT: Shortcut = pdf("Ctrl+−", "Zoom out");
pub const FIT_WIDTH: Shortcut = pdf("Ctrl+0", "Fit the page's width");
pub const LARGER: Shortcut = epub("Ctrl++", "Larger text");
pub const SMALLER: Shortcut = epub("Ctrl+−", "Smaller text");

pub const COLOURS: Shortcut = both(
    "1 2 3 4",
    "Mark the selection in that colour (with none, choose the colour)",
);
pub const AREA: Shortcut = pdf("A", "Area tool: clip a figure, table or equation");
pub const SELECTION_MENU: Shortcut = pdf("Menu / Return", "Selection menu (in Reading view)");
pub const DELETE_MARK: Shortcut = pdf("Delete", "Remove the selected mark");
pub const LET_GO: Shortcut = pdf("Escape", "Let go of the selected mark");
pub const CARET: Shortcut = pdf("F7", "Caret browsing: select text with the keyboard");

pub const START_OPEN: Shortcut = both("Ctrl+O", "Open a file");
pub const START_PREFERENCES: Shortcut = both("Ctrl+,", "Preferences");

pub const SECTIONS: &[(&str, &[Shortcut])] = &[
    (
        "Everywhere",
        &[
            PALETTE, SHORTCUTS, FIND, CITE, PRINT, UNDO, REDO, PANELS, FULLSCREEN, CLOSE_TAB,
        ],
    ),
    (
        "Moving through",
        &[
            PDF_PAGES,
            PDF_ENDS,
            EPUB_CHAPTERS,
            EPUB_PAGES,
            BACK,
            FORWARD,
            BOOKMARK,
        ],
    ),
    (
        "Views and panels",
        &[
            READING, NOTEBOOK, ZOOM_IN, ZOOM_OUT, FIT_WIDTH, LARGER, SMALLER,
        ],
    ),
    (
        "Marking",
        &[COLOURS, AREA, SELECTION_MENU, DELETE_MARK, LET_GO, CARET],
    ),
    ("In the start window", &[START_OPEN, START_PREFERENCES]),
];

fn reader_note(reader: Reader) -> Option<&'static str> {
    match reader {
        Reader::Both => None,
        Reader::Pdf => Some("PDF"),
        Reader::Epub => Some("EPUB"),
    }
}

/// The Keyboard shortcuts window, over `parent`.
pub fn show(parent: &impl IsA<gtk4::Window>) {
    let page = adw::PreferencesPage::new();
    for (title, items) in SECTIONS {
        let group = adw::PreferencesGroup::new();
        group.set_title(title);
        for s in *items {
            let row = adw::ActionRow::new();
            row.set_title(s.what);
            if let Some(note) = reader_note(s.reader) {
                row.set_subtitle(note);
            }
            let keys = gtk4::Label::new(Some(s.keys));
            keys.add_css_class("monospace");
            keys.add_css_class("dim-label");
            keys.set_wrap(true);
            keys.set_justify(gtk4::Justification::Right);
            keys.set_max_width_chars(26);
            row.add_suffix(&keys);
            row.upcast_ref::<gtk4::Widget>()
                .update_property(&[gtk4::accessible::Property::Description(s.keys)]);
            group.add(&row);
        }
        page.add(&group);
    }
    let header = adw::HeaderBar::new();
    let view = adw::ToolbarView::new();
    view.add_top_bar(&header);
    view.set_content(Some(&page));
    let window = adw::Window::builder()
        .title("Keyboard shortcuts")
        .default_width(560)
        .default_height(640)
        .modal(true)
        .transient_for(parent)
        .content(&view)
        .build();
    let keys = gtk4::EventControllerKey::new();
    let weak = window.downgrade();
    keys.connect_key_pressed(move |_, keyval, _, _| {
        if keyval == gtk4::gdk::Key::Escape {
            if let Some(w) = weak.upgrade() {
                w.close();
            }
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    window.add_controller(keys);
    window.present();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_key_means_two_things_in_one_reader() {
        let all: Vec<&Shortcut> = SECTIONS
            .iter()
            .filter(|(t, _)| *t != "In the start window")
            .flat_map(|(_, items)| items.iter())
            .collect();
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                let overlap =
                    a.reader == b.reader || a.reader == Reader::Both || b.reader == Reader::Both;
                assert!(
                    !(overlap && a.keys == b.keys),
                    "{} is both {:?} and {:?}",
                    a.keys,
                    a.what,
                    b.what
                );
            }
        }
    }

    #[test]
    fn every_shortcut_is_listed_once() {
        let mut seen = std::collections::HashSet::new();
        for (_, items) in SECTIONS {
            for s in *items {
                assert!(seen.insert((s.keys, s.what)), "{} listed twice", s.what);
            }
        }
    }
}
