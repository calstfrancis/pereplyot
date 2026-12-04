use super::*;

/// Export every bookmark and annotation — format, grouping and citation key chosen in a
/// dialog (see [`crate::export`]).
pub(super) fn export_notes(
    host: &Rc<dyn ReaderHost>,
    reader: &Rc<RefCell<ReaderState>>,
    title: &str,
    reader_window: &crate::reader_host::HostWindow,
    hash: &str,
) {
    let (items, bookmarks, clips, path) = {
        let r = reader.borrow();
        let items =
            crate::export::items_with_figures(&r.store.sidecar(), &r.page_labels, Some(hash));
        let clips = crate::export::clips_of(&r.store.sidecar());
        let bookmarks = r
            .bookmarks
            .iter()
            .map(|&p| {
                let label = crate::page_numbers::label(&r.page_labels, p);
                format!("p. {label}")
            })
            .collect();
        (items, bookmarks, clips, r.path.clone())
    };
    crate::export::show_export_dialog(
        host,
        &reader_window.get(),
        title,
        items,
        bookmarks,
        Some(path),
        clips,
    );
}

/// What a numbering that gives file page `start` (1-based) the number `label` does to the
/// whole document, said in a few lines for the dialog to show before anything is set.
fn numbering_preview(start: u32, label: i64, count: u16) -> String {
    let ov = fond_annot::PageLabelOverride {
        start_page: start,
        start_label: label,
    };
    let labels = crate::page_numbers::from_override(&ov, count);
    let name = |p: u32| crate::page_numbers::label(&labels, p);
    let count = count as u32;
    let mut lines = Vec::new();
    if let Some(first) = crate::page_numbers::first_numbered(&ov).filter(|&f| f > 1) {
        let front = (first - 1).min(count);
        lines.push(if front == 1 {
            "File page 1 becomes i".to_string()
        } else {
            format!("File pages 1 to {front} become i to {}", name(front))
        });
        if first != start && first <= count {
            lines.push(format!("File page {first} becomes 1"));
        }
    }
    lines.push(format!(
        "This page, file page {start}, becomes {}",
        name(start)
    ));
    if count > start {
        lines.push(format!(
            "The last page, file page {count}, becomes {}",
            name(count)
        ));
    }
    lines.join("\n")
}

/// The number printed on file page `file` (1-based), read from the head or foot of it and the
/// pages around it, where enough of them agree.
fn printed_number_guess(r: &ReaderState, file: u32) -> Option<i64> {
    let count = r.count as u32;
    let samples: Vec<(u32, Vec<i64>)> = (file.saturating_sub(4).max(1)..=(file + 4).min(count))
        .filter_map(|p| {
            let index = (p - 1) as u16;
            let (words, height) = match r.scan_text.words(index) {
                Some(words) => (words.to_vec(), r.geom(index)?.display_size().1),
                None => {
                    let raw = crate::reflow::extract::extract_page(r.doc.as_ref()?, index)?;
                    (raw.words, raw.height)
                }
            };
            let height = height.max(1.0);
            let found = crate::page_numbers::numbers_at_edges(
                words
                    .iter()
                    .map(|w| (w.text.as_str(), w.centre_y() / height)),
            );
            Some((p, found))
        })
        .collect();
    let guess = file as i64 + crate::page_numbers::guess_offset(&samples)?;
    (guess >= 1).then_some(guess)
}

/// Set the numbers printed in this document by naming the number printed on the current page:
/// later pages count up from it and earlier ones become front matter (i, ii, iii). It replaces
/// the PDF's own numbering where that is missing or wrong, and can be removed again. Stored
/// through the host (`page_label_override`) and applied to the open reader at once.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_page_number_dialog(
    host: &Rc<dyn ReaderHost>,
    reader: &Rc<RefCell<ReaderState>>,
    page_entry: &gtk4::Entry,
    page_of_label: &gtk4::Label,
    prev: &gtk4::Button,
    next: &gtk4::Button,
    bookmark_button: &gtk4::Button,
    rebuild_notes: &Rc<dyn Fn()>,
    reader_window: &crate::reader_host::HostWindow,
) {
    let (page, count, native, shown, guess, read) = {
        let r = reader.borrow();
        (
            r.page,
            r.count,
            r.native_labels.clone(),
            crate::page_numbers::label(&r.page_labels, r.page as u32 + 1),
            printed_number_guess(&r, r.page as u32 + 1),
            r.labels_read,
        )
    };
    let file = page as u32 + 1;
    let current = host.page_label_override();
    let has_native = native.iter().any(|l| l.is_some());

    let dialog = adw::Window::new();
    dialog.set_title(Some("Page numbers"));
    dialog.set_modal(true);
    // Modal against the reader window, not the main library window — see the same note on
    // `show_pdf_note_dialog`.
    dialog.set_transient_for(Some(&reader_window.get()));
    dialog.set_default_size(420, -1);

    let view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.add_css_class("fond-chrome");
    header.set_show_start_title_buttons(false);
    header.set_show_end_title_buttons(false);
    let cancel = gtk4::Button::with_label("Cancel");
    let set_button = gtk4::Button::with_label("Set");
    set_button.add_css_class("suggested-action");
    header.pack_start(&cancel);
    header.pack_end(&set_button);
    view.add_top_bar(&header);

    let page_ui = adw::PreferencesPage::new();
    let group = adw::PreferencesGroup::new();
    let mut about = format!("You are on page {file} of {count} in the file.");
    if current.is_none() && has_native && read {
        about.push_str(&format!(
            " The numbers printed on the pages make it “{shown}”; numbers you set here replace them."
        ));
    } else if current.is_none() && has_native {
        about.push_str(&format!(
            " The PDF numbers it “{shown}”; numbers you set here replace the PDF's."
        ));
    }
    group.set_description(Some(&about));
    let entry = adw::EntryRow::new();
    entry.set_title("Number printed on this page");
    entry.set_input_purpose(gtk4::InputPurpose::Digits);
    let known = shown
        .parse::<i64>()
        .ok()
        .filter(|_| current.is_some() || has_native);
    if let Some(n) = known.or(guess) {
        entry.set_text(&n.to_string());
    }
    group.add(&entry);
    let found = adw::ActionRow::new();
    let use_found = gtk4::Button::with_label("Use");
    use_found.set_valign(gtk4::Align::Center);
    use_found.add_css_class("flat");
    if let Some(g) = guess {
        found.set_title(&format!("Printed on this page: {g}"));
        found.add_prefix(&gtk4::Image::from_icon_name("edit-find-symbolic"));
        found.add_suffix(&use_found);
        group.add(&found);
        let entry = entry.clone();
        use_found.connect_clicked(move |_| {
            entry.set_text(&g.to_string());
            entry.grab_focus();
        });
    }
    let result = adw::ActionRow::new();
    result.set_use_markup(false);
    result.set_title_lines(0);
    result.set_subtitle_lines(0);
    result.add_css_class("property");
    group.add(&result);
    page_ui.add(&group);

    let apply: Rc<dyn Fn(Option<fond_annot::PageLabelOverride>)> = {
        let host = host.clone();
        let dialog = dialog.clone();
        let reader = reader.clone();
        let page_entry = page_entry.clone();
        let page_of_label = page_of_label.clone();
        let prev = prev.clone();
        let next = next.clone();
        let bookmark_button = bookmark_button.clone();
        let rebuild_notes = rebuild_notes.clone();
        let native = native.clone();
        Rc::new(move |ov| {
            host.set_page_label_override(ov);
            let labels = crate::page_numbers::resolve(&native, ov, count);
            reader.borrow_mut().page_labels = labels.clone();
            let bookmarks = reader.borrow().bookmarks.clone();
            update_page_display(
                &page_entry,
                &page_of_label,
                &prev,
                &next,
                &bookmark_button,
                page,
                count,
                &labels,
                &bookmarks,
            );
            rebuild_notes();
            host.notify(match (ov.is_some(), has_native) {
                (true, _) => "Page numbers set",
                (false, true) => "Using the PDF's own page numbers again",
                (false, false) => "Page numbers removed",
            });
            dialog.close();
        })
    };

    if current.is_some() {
        let remove_group = adw::PreferencesGroup::new();
        let remove = gtk4::Button::with_label(if has_native {
            "Use the PDF's own numbers"
        } else {
            "Remove page numbers"
        });
        remove.add_css_class("destructive-action");
        remove.add_css_class("pill");
        remove.set_halign(gtk4::Align::Center);
        let apply = apply.clone();
        remove.connect_clicked(move |_| apply(None));
        remove_group.add(&remove);
        page_ui.add(&remove_group);
    }

    let parsed = {
        let entry = entry.clone();
        move || entry.text().trim().parse::<i64>().ok().filter(|&n| n >= 1)
    };
    let refresh = {
        let entry = entry.clone();
        let result = result.clone();
        let set_button = set_button.clone();
        let found = found.clone();
        let use_found = use_found.clone();
        let parsed = parsed.clone();
        move || {
            let text = entry.text();
            let value = parsed();
            match value {
                Some(n) => {
                    result.set_title("Result");
                    result.set_subtitle(&numbering_preview(file, n, count));
                    entry.remove_css_class("error");
                }
                None if text.trim().is_empty() => {
                    result.set_title("Type the number you see printed on this page");
                    result.set_subtitle(
                        "The pages around it count on from it, and those before page 1 become \
                         front matter: i, ii, iii.",
                    );
                    entry.remove_css_class("error");
                }
                None => {
                    result.set_title("A number from 1 up, please");
                    result.set_subtitle(
                        "Pages before your page 1 are numbered i, ii, iii for you. On one of \
                         those, go to the page numbered 1 and set it there.",
                    );
                    entry.add_css_class("error");
                }
            }
            set_button.set_sensitive(value.is_some());
            if let Some(g) = guess {
                let same = value == Some(g);
                use_found.set_visible(!same);
                found.set_subtitle(if same {
                    "Read from the head or foot of the page. Check it against what you see."
                } else {
                    "Read from the head or foot of this page and the ones beside it"
                });
            }
        }
    };
    refresh();
    entry.connect_changed({
        let refresh = refresh.clone();
        move |_| refresh()
    });

    let set = {
        let apply = apply.clone();
        move || {
            if let Some(n) = parsed() {
                apply(Some(fond_annot::PageLabelOverride {
                    start_page: file,
                    start_label: n,
                }));
            }
        }
    };
    {
        let set = set.clone();
        entry.connect_entry_activated(move |_| set());
    }
    set_button.connect_clicked(move |_| set());
    {
        let dialog = dialog.clone();
        cancel.connect_clicked(move |_| dialog.close());
    }
    let keys = gtk4::EventControllerKey::new();
    {
        let dialog = dialog.clone();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                dialog.close();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
    }
    dialog.add_controller(keys);

    view.set_content(Some(&page_ui));
    dialog.set_content(Some(&view));
    dialog.present();
    entry.grab_focus();
}

/// A small modal for adding a freestanding marginal note (`AnnotationKind::Note`) to the
/// PDF reader's *current* page — unlike Highlight/Underline/Strikeout, a note isn't tied to
/// a drawn region, so there's no drag gesture for it, just this prompt. Saves straight into
/// `reader`'s in-memory sidecar and to disk, the same `annots/<key>.json` the drag gesture
/// writes. When opened right after a "Select text" drag on this page, the note carries that
/// selection's real quadpoints (see `last_selection`), so — unlike a plain marginal note on
/// blank page — it does need a re-render (`refresh`) afterward to show up on the page.
pub(super) fn show_pdf_note_dialog(
    host: &Rc<dyn ReaderHost>,
    reader: &Rc<RefCell<ReaderState>>,
    reader_window: &crate::reader_host::HostWindow,
    at: Option<[f64; 2]>,
) {
    let current_page = reader.borrow().page as u32 + 1;

    let dialog = adw::Window::new();
    dialog.set_title(Some(&format!(
        "Note on page {}",
        crate::page_numbers::label(&reader.borrow().page_labels, current_page)
    )));
    dialog.set_modal(true);
    // Modal against the reader window itself, not the main library window — otherwise
    // opening this from within the reader leaves the reader interactive but blocks the
    // library behind it, which is backwards and is what "the reader blocks the library"
    // reports were actually seeing (the reader's own top-level window was never modal).
    dialog.set_transient_for(Some(&reader_window.get()));
    dialog.set_default_size(420, 260);

    let view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.add_css_class("fond-chrome");
    header.set_show_start_title_buttons(false);
    header.set_show_end_title_buttons(false);
    let cancel = gtk4::Button::with_label("Cancel");
    let save = gtk4::Button::with_label("Save");
    save.add_css_class("suggested-action");
    header.pack_start(&cancel);
    header.pack_end(&save);
    view.add_top_bar(&header);

    let text_view = gtk4::TextView::new();
    text_view.set_wrap_mode(gtk4::WrapMode::Word);
    text_view.set_margin_top(8);
    text_view.set_margin_bottom(8);
    text_view.set_margin_start(8);
    text_view.set_margin_end(8);

    // Pre-fill with the last "Select text" copy, quoted with its page number, if it was made
    // on this same page — consumed either way so a stale selection from another page doesn't
    // linger into some later, unrelated note. Its quadpoints (if any) carry over onto the
    // created annotation too, so the note anchors to — and stays visibly marked at — the
    // actual selected text on the page, rather than being a page-only marginal note.
    let onto = selection_mark(&reader.borrow()).filter(|_| {
        let r = reader.borrow();
        r.last_selection
            .as_ref()
            .is_some_and(|(p, _, _)| *p == r.page)
    });
    let (selection_quads, selection_quote) = {
        let mut r = reader.borrow_mut();
        match r.last_selection.take() {
            Some((sel_page, text, quads)) if sel_page == r.page => (quads, Some(text)),
            _ => (Vec::new(), None),
        }
    };

    let scrolled = gtk4::ScrolledWindow::new();
    scrolled.set_vexpand(true);
    scrolled.set_child(Some(&text_view));
    let body = gtk4::Box::new(Orientation::Vertical, 0);
    if let Some(quote) = &selection_quote {
        let quote_label = gtk4::Label::new(Some(quote));
        quote_label.set_wrap(true);
        quote_label.set_xalign(0.0);
        quote_label.set_selectable(true);
        quote_label.add_css_class("dim-label");
        quote_label.set_margin_top(8);
        quote_label.set_margin_start(12);
        quote_label.set_margin_end(12);
        body.append(&quote_label);
    }
    body.append(&scrolled);
    view.set_content(Some(&body));
    dialog.set_content(Some(&view));

    {
        let dialog = dialog.clone();
        cancel.connect_clicked(move |_| dialog.close());
    }
    {
        let dialog = dialog.clone();
        let host = host.clone();
        let host = host.clone();
        let reader = reader.clone();
        let text_view = text_view.clone();
        save.connect_clicked(move |_| {
            let buffer = text_view.buffer();
            let text = buffer
                .text(&buffer.start_iter(), &buffer.end_iter(), false)
                .trim()
                .to_string();
            if text.is_empty() {
                host.notify("Note is empty");
                return;
            }

            if let Some(id) = &onto {
                let store = reader.borrow().store.clone();
                match store.amend(id, |a| a.note = Some(text.clone())) {
                    Ok(_) => {
                        host.notify("Note added");
                        dialog.close();
                    }
                    Err(e) => host.notify(&e),
                }
                return;
            }
            let mut annotation = fond_annot::Annotation::drawn(
                fond_annot::AnnotationKind::Note,
                current_page,
                selection_quads.clone(),
                selection_quote.clone(),
                Some(text),
                None,
            );
            if selection_quads.is_empty() {
                annotation.set_position(Some(
                    at.unwrap_or_else(|| sticky_default_position(&reader.borrow(), current_page)),
                ));
            }
            let store = reader.borrow().store.clone();
            match store.add(annotation.clone()) {
                Ok(()) => {
                    if annotation.snippet.is_some() {
                        auto_notebook(&host, &reader, &annotation);
                    }
                    host.notify("Note added");
                    dialog.close();
                }
                Err(e) => host.notify(&e),
            }
        });
    }

    dialog.present();
    // After presenting: the selectable quote above would otherwise take the focus.
    text_view.grab_focus();
}

/// Where a sticky note goes when nobody chose a spot: down the page's top-right corner, below
/// the ones already there.
fn sticky_default_position(r: &ReaderState, page: u32) -> [f64; 2] {
    let stacked = r
        .store
        .sidecar()
        .annotations
        .iter()
        .filter(|a| a.page == Some(page) && shapes::shape_of(a) == shapes::Shape::Sticky)
        .count() as f64;
    let Some(geom) = r.geom((page - 1) as u16) else {
        return [20.0, 780.0];
    };
    let (dw, dh) = geom.display_size();
    let (x, y) = geom.px_to_pdf(
        dw as f64 - shapes::STICKY_PT - 12.0,
        12.0 + stacked * (shapes::STICKY_PT + 6.0),
        dw as f64,
        dh as f64,
    );
    [x, y]
}

#[cfg(test)]
mod tests {
    use super::numbering_preview;

    #[test]
    fn the_preview_names_front_matter_this_page_and_the_last() {
        assert_eq!(
            numbering_preview(10, 1, 311),
            "File pages 1 to 9 become i to ix\n\
             This page, file page 10, becomes 1\n\
             The last page, file page 311, becomes 302"
        );
        assert_eq!(
            numbering_preview(1, 5, 1),
            "This page, file page 1, becomes 5"
        );
        assert!(numbering_preview(2, 1, 3).starts_with("File page 1 becomes i\n"));
        assert_eq!(
            numbering_preview(45, 37, 50),
            "File pages 1 to 8 become i to viii\n\
             File page 9 becomes 1\n\
             This page, file page 45, becomes 37\n\
             The last page, file page 50, becomes 42"
        );
    }
}
