use super::*;
use crate::commands::{self, Command};

fn clicked(button: &impl IsA<gtk4::Button>) -> impl Fn() + 'static {
    let button = button.clone().upcast::<gtk4::Button>();
    move || button.emit_clicked()
}

fn toggled(button: &impl IsA<gtk4::ToggleButton>) -> impl Fn() + 'static {
    let button = button.clone().upcast::<gtk4::ToggleButton>();
    move || button.set_active(!button.is_active())
}

fn short(text: &str, n: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > n {
        format!("{}…", flat.chars().take(n).collect::<String>())
    } else {
        flat
    }
}

/// Open the Ctrl+K palette for this reader.
pub(super) fn open(ui: &PdfUi) {
    let mut list: Vec<Command> = Vec::new();
    let mut add = |title: &str, hint: &str, run: Rc<dyn Fn()>| {
        list.push(Command {
            title: title.to_string(),
            hint: hint.to_string(),
            run,
        });
    };
    for p in crate::posture::Posture::ALL {
        let notes = ui.notes_toggle.clone();
        let notebook = ui.notebook_toggle.clone();
        let sidebar = ui.sidebar_toggle.clone();
        add(
            &format!("Posture: {}", p.name()),
            p.tooltip(),
            Rc::new(move || {
                let (n, b) = p.panes();
                if p == crate::posture::Posture::Read {
                    sidebar.set_active(false);
                }
                notes.set_active(n);
                notebook.set_active(b);
            }),
        );
    }
    add(
        "Caret browsing on the page (select with the keyboard)",
        crate::shortcuts::CARET.keys,
        {
            let ui = ui.clone();
            Rc::new(move || caret::toggle(&ui))
        },
    );
    if let Some(run) = ui.host.details_action() {
        let window = ui.reader_window.clone();
        add(
            "Document details (title, authors, citation style)…",
            "Citation",
            Rc::new(move || run(&window.get())),
        );
    }
    add("Share my notes on this document…", "Layers", {
        let ui = ui.clone();
        Rc::new(move || super::layers_ui::share(&ui))
    });
    add("Add a layer: someone else's notes…", "Layers", {
        let ui = ui.clone();
        Rc::new(move || super::layers_ui::add(&ui))
    });
    for (layer, on) in ui.reader.borrow().layers.iter() {
        let name = layer.name.clone();
        let ui2 = ui.clone();
        add(
            &format!("{} {name}'s notes", if *on { "Hide" } else { "Show" }),
            "Layers",
            {
                let name = name.clone();
                Rc::new(move || super::layers_ui::toggle(&ui2, &name))
            },
        );
        let ui3 = ui.clone();
        add(
            &format!("Take {name}'s marks on this page into my notes"),
            "Layers",
            {
                let name = name.clone();
                Rc::new(move || super::layers_ui::adopt_page(&ui3, &name))
            },
        );
        let ui4 = ui.clone();
        add(&format!("Remove {name}'s layer"), "Layers", {
            let name = name.clone();
            Rc::new(move || super::layers_ui::remove(&ui4, &name))
        });
    }
    add("Keyboard shortcuts", crate::shortcuts::SHORTCUTS.keys, {
        let window = ui.reader_window.clone();
        Rc::new(move || crate::shortcuts::show(&window.get()))
    });
    add("Print…", crate::shortcuts::PRINT.keys, {
        let ui = ui.clone();
        Rc::new(move || selection::open_print(&ui.reader, &ui.reader_tab.window_handle()))
    });
    add(
        "Reading mode",
        crate::shortcuts::READING.keys,
        Rc::new(toggled(&ui.text_toggle)),
    );
    add(
        "Notebook",
        crate::shortcuts::NOTEBOOK.keys,
        Rc::new(toggled(&ui.notebook_toggle)),
    );
    add("Notes sidebar", "", Rc::new(toggled(&ui.notes_toggle)));
    add(
        "Contents and thumbnails",
        "",
        Rc::new(toggled(&ui.sidebar_toggle)),
    );
    add(
        "Continuous scroll",
        "View",
        Rc::new(toggled(&ui.continuous_toggle)),
    );
    add(
        "Two-page view",
        "View",
        Rc::new(toggled(&ui.two_page_toggle)),
    );
    add(
        "Split view: side by side",
        "View",
        Rc::new(clicked(&ui.split_side_button)),
    );
    add(
        "Split view: top and bottom",
        "View",
        Rc::new(clicked(&ui.split_stack_button)),
    );
    add("Rotate page", "View", Rc::new(clicked(&ui.rotate_button)));
    add(
        "Change page colours (dark, sepia, normal)",
        "View",
        Rc::new(clicked(&ui.invert_button)),
    );
    add(
        "Fit width",
        crate::shortcuts::FIT_WIDTH.keys,
        Rc::new(clicked(&ui.zoom_fit_width)),
    );
    add("Fit page", "Zoom", Rc::new(clicked(&ui.zoom_fit_page)));
    add(
        "Zoom in",
        crate::shortcuts::ZOOM_IN.keys,
        Rc::new(clicked(&ui.zoom_in)),
    );
    add(
        "Zoom out",
        crate::shortcuts::ZOOM_OUT.keys,
        Rc::new(clicked(&ui.zoom_out)),
    );
    add("Search in this document", crate::shortcuts::FIND.keys, {
        let entry = ui.search_entry.clone();
        Rc::new(move || {
            entry.grab_focus();
        })
    });
    add(
        "Bookmark this page",
        crate::shortcuts::BOOKMARK.keys,
        Rc::new(clicked(&ui.bookmark_button)),
    );
    add(
        "Add a note on this page…",
        "",
        Rc::new(clicked(&ui.note_button)),
    );
    add(
        "Set page numbering…",
        "",
        Rc::new(clicked(&ui.page_num_button)),
    );
    add(
        "Back to where you followed a link from",
        crate::shortcuts::BACK.keys,
        Rc::new(clicked(&ui.link_back)),
    );
    add(
        "Forward again",
        crate::shortcuts::FORWARD.keys,
        Rc::new(clicked(&ui.link_forward)),
    );
    if let Some(run) = ui.host.library_action() {
        add("Add to Library", "", run);
    }
    if let Some((label, run)) = crate::library_offer(&ui.host) {
        add(&label, "", run);
    }
    add("Export notes…", "", Rc::new(clicked(&ui.export_button)));
    add(
        "Save a copy with annotations…",
        "",
        Rc::new(clicked(&ui.copy_button)),
    );
    add(
        "Open in a new window",
        "",
        Rc::new(clicked(&ui.popout_button)),
    );
    for (i, colour) in crate::palette::HIGHLIGHT_COLORS.iter().enumerate() {
        let _ = colour;
        let ui = ui.clone();
        add(
            &format!("Mark the selection: {}", crate::palette::highlight_label(i)),
            &format!("{}", i + 1),
            Rc::new(move || {
                let mark = ui.quick_mark.borrow().clone();
                if let Some(mark) = mark {
                    mark(i);
                }
            }),
        );
    }

    for entry in ui.outline.borrow().iter() {
        let Some(page) = entry.page else { continue };
        let indent = "  ".repeat(entry.depth.min(4) as usize);
        let reader = ui.reader.clone();
        add(
            &format!("{indent}Go to: {}", entry.title),
            &format!("p. {page}"),
            Rc::new(move || {
                let target = page
                    .saturating_sub(1)
                    .min(reader.borrow().count.saturating_sub(1));
                jump(&reader, target, JumpKind::Outline);
            }),
        );
    }
    {
        let r = ui.reader.borrow();
        let mut notes: Vec<fond_annot::Annotation> = r
            .store
            .sidecar()
            .annotations
            .iter()
            .filter(|a| a.page.is_some())
            .cloned()
            .collect();
        notes.sort_by_key(|a| a.page);
        for a in notes {
            let page = a.page.unwrap_or(1);
            let label = crate::page_numbers::label(&r.page_labels, page);
            let title = a
                .snippet
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .or(a.note.as_deref())
                .map_or_else(|| "(mark)".to_string(), |s| short(s, 70));
            let reader = ui.reader.clone();
            let id = a.id.clone();
            add(
                &format!("Note: {title}"),
                &format!("p. {label}"),
                Rc::new(move || {
                    let target = (page.saturating_sub(1))
                        .min(reader.borrow().count.saturating_sub(1) as u32)
                        as u16;
                    jump(&reader, target, JumpKind::Annotation);
                    mark_edit::flash(&reader, &id);
                }),
            );
        }
    }

    let dynamic: commands::Dynamic = {
        let reader = ui.reader.clone();
        let entry = ui.page_entry.clone();
        Rc::new(move |query: &str| {
            let q = query.trim();
            if q.is_empty() {
                return Vec::new();
            }
            let r = reader.borrow();
            let Some(target) = crate::page_numbers::find(&r.page_labels, r.count as u32, q) else {
                return Vec::new();
            };
            let name = crate::page_numbers::name(&r.page_labels, target);
            let entry = entry.clone();
            let text = q.to_string();
            vec![Command::new(
                format!("Go to page {name}"),
                "Page",
                move || {
                    entry.set_text(&text);
                    entry.emit_activate();
                },
            )]
        })
    };
    commands::show(&ui.reader_window.get(), list, Some(dynamic));
}
