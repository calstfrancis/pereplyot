//! The Cite button: what this document is, the ways to cite it, and handing it to a reference
//! manager, in one popover rebuilt each time it opens so it shows the record as it is now.

use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{gdk, gio, Orientation};

use crate::reader_host::HostWindow;
use crate::{Citation, CiteForm, LibraryState, ReaderHost};

fn copy(host: &Rc<dyn ReaderHost>, text: &str, what: &str) {
    if let Some(display) = gdk::Display::default() {
        display.clipboard().set_text(text);
        host.notify(&format!("Copied {what}"));
    }
}

fn save(
    host: &Rc<dyn ReaderHost>,
    window: &HostWindow,
    text: String,
    folder: &std::path::Path,
    name: String,
) {
    let dialog = gtk4::FileDialog::builder()
        .title("Save the reference")
        .initial_name(name)
        .initial_folder(&gio::File::for_path(folder))
        .build();
    let host = host.clone();
    dialog.save(Some(&window.get()), gio::Cancellable::NONE, move |result| {
        let Some(path) = result.ok().and_then(|f| f.path()) else {
            return;
        };
        match crate::fsutil::write_atomic(&path, text.as_bytes()) {
            Ok(()) => host.notify(&format!(
                "Saved {}",
                path.file_name()
                    .map(|n| n.to_string_lossy())
                    .unwrap_or_default()
            )),
            Err(e) => host.notify(&format!("Couldn't save it: {e}")),
        }
    });
}

fn caption(text: &str) -> gtk4::Label {
    let label = gtk4::Label::new(Some(text));
    label.set_xalign(0.0);
    label.set_wrap(true);
    label.set_max_width_chars(36);
    label.add_css_class("dim-label");
    label
}

fn fill(
    rows: &gtk4::Box,
    popover: &gtk4::Popover,
    host: &Rc<dyn ReaderHost>,
    window: &HostWindow,
    locator: &Rc<dyn Fn() -> String>,
    citation: Citation,
) {
    while let Some(child) = rows.first_child() {
        rows.remove(&child);
    }
    let details = crate::details_runner(host, window);

    match &citation.summary {
        Some((title, byline)) => {
            let heading = gtk4::Label::new(Some(title));
            heading.set_xalign(0.0);
            heading.set_wrap(true);
            heading.set_max_width_chars(36);
            heading.add_css_class("heading");
            rows.append(&heading);
            if !byline.is_empty() {
                rows.append(&caption(byline));
            }
        }
        None => {
            let heading = gtk4::Label::new(Some("No details yet"));
            heading.set_xalign(0.0);
            heading.add_css_class("heading");
            rows.append(&heading);
            if details.is_some() {
                rows.append(&caption(
                    "Add its title and authors to copy a footnote, a reference or BibTeX.",
                ));
            }
        }
    }
    if let Some(key) = &citation.key {
        let cited = caption(&format!("Cited as @{key}"));
        cited.add_css_class("caption");
        cited.set_selectable(true);
        rows.append(&cited);
    }

    match &citation.library {
        LibraryState::Add(name, run) => {
            // Not `.flat`: a flat suggested-action button renders its text invisible.
            let add = gtk4::Button::with_label(&format!("Add to {name}"));
            add.add_css_class("suggested-action");
            add.set_margin_top(6);
            let (popover, run) = (popover.clone(), run.clone());
            add.connect_clicked(move |_| {
                popover.popdown();
                run();
            });
            rows.append(&add);
        }
        LibraryState::In(name) => {
            let note = caption(&format!("In {name}"));
            note.set_margin_top(6);
            rows.append(&note);
        }
        LibraryState::Missing(name) if citation.bibtex.is_some() => {
            let note = caption(&format!(
                "{name} isn't installed here. Any other reference manager can take the BibTeX or \
                 RIS below."
            ));
            note.add_css_class("caption");
            note.set_margin_top(6);
            rows.append(&note);
        }
        LibraryState::Missing(_) | LibraryState::Unknown => {}
    }

    let actions = gtk4::Box::new(Orientation::Vertical, 2);
    let action = |label: &str, run: Rc<dyn Fn()>| {
        let button = crate::popover_button(label, false);
        let popover = popover.clone();
        button.connect_clicked(move |_| {
            popover.popdown();
            run();
        });
        actions.append(&button);
    };
    if host.cite_text(CiteForm::Footnote, "").is_some() {
        for (label, form, what) in [
            ("Copy footnote", CiteForm::Footnote, "the footnote"),
            ("Copy reference", CiteForm::Reference, "the reference"),
        ] {
            let (host, locator) = (host.clone(), locator.clone());
            action(
                label,
                Rc::new(move || {
                    if let Some(text) = host.cite_text(form, &locator()) {
                        copy(&host, &text, what);
                    }
                }),
            );
        }
    }
    if let Some(bibtex) = citation.bibtex.clone() {
        let host = host.clone();
        action(
            "Copy BibTeX",
            Rc::new(move || copy(&host, &bibtex, "the BibTeX")),
        );
    }
    if let Some(key) = citation.key.clone() {
        let host = host.clone();
        action(
            &format!("Copy @{key}"),
            Rc::new(move || copy(&host, &format!("@{key}"), "the key")),
        );
    }
    if let Some((folder, stem)) = citation.save_as.clone() {
        for (label, text, ext) in [
            ("Save as BibTeX (.bib)…", citation.bibtex.clone(), "bib"),
            ("Save as RIS (.ris)…", citation.ris.clone(), "ris"),
        ] {
            let Some(text) = text else { continue };
            let (host, window, folder, name) = (
                host.clone(),
                window.clone(),
                folder.clone(),
                format!("{stem}.{ext}"),
            );
            action(
                label,
                Rc::new(move || save(&host, &window, text.clone(), &folder, name.clone())),
            );
        }
    }
    if let Some(run) = details {
        let label = if citation.summary.is_some() {
            "Edit details…"
        } else {
            "Add details…"
        };
        action(label, run);
    }
    if actions.first_child().is_some() {
        let separator = crate::popover_separator();
        rows.append(&separator);
        rows.append(&actions);
    }
}

/// The status bar's Cite button, or `None` when the host has nothing to offer for this document.
/// `locator` gives the printed page being read, for the footnote.
pub fn button(
    host: &Rc<dyn ReaderHost>,
    window: &HostWindow,
    locator: Rc<dyn Fn() -> String>,
) -> Option<gtk4::MenuButton> {
    host.citation()?;
    let button = gtk4::MenuButton::new();
    let label = gtk4::Label::new(Some("Cite"));
    button.set_child(Some(&label));
    button.add_css_class("flat");
    button.add_css_class("status-name");
    button.set_tooltip_text(Some(
        "Cite this document, copy its BibTeX, or add it to a reference manager (Ctrl+Shift+C)",
    ));
    button.update_property(&[gtk4::accessible::Property::Label("Cite")]);
    let rows = gtk4::Box::new(Orientation::Vertical, 4);
    rows.set_margin_top(10);
    rows.set_margin_bottom(8);
    rows.set_margin_start(10);
    rows.set_margin_end(10);
    rows.set_width_request(280);
    let popover = gtk4::Popover::new();
    popover.set_child(Some(&rows));
    {
        let (host, window, popover_for_fill) = (host.clone(), window.clone(), popover.clone());
        popover.connect_show(move |p| match host.citation() {
            Some(citation) => fill(&rows, &popover_for_fill, &host, &window, &locator, citation),
            None => p.popdown(),
        });
    }
    button.set_popover(Some(&popover));
    Some(button)
}

/// Puts the Cite button in `slot`; Ctrl+Shift+C opens it while `tab` is the selected tab.
pub fn install(
    host: &Rc<dyn ReaderHost>,
    tab: &crate::reader_host::ReaderTab,
    locator: Rc<dyn Fn() -> String>,
    slot: &gtk4::Box,
) {
    let Some(button) = button(host, &tab.window_handle(), locator) else {
        slot.set_visible(false);
        return;
    };
    slot.append(&button);
    crate::reader_host::set_tab_cite_button(tab, &button);
}

/// Clicking the document's title in the header opens its details, where the host has them.
pub fn title_opens_details(
    host: &Rc<dyn ReaderHost>,
    window: &HostWindow,
    title: &impl IsA<gtk4::Widget>,
) {
    let Some(run) = crate::details_runner(host, window) else {
        return;
    };
    title.set_tooltip_text(Some("Document details (title, authors, citation)"));
    title.set_cursor_from_name(Some("pointer"));
    let click = gtk4::GestureClick::new();
    click.connect_released(move |gesture, _, _, _| {
        gesture.set_state(gtk4::EventSequenceState::Claimed);
        run();
    });
    title.add_controller(click);
}
