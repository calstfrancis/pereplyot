use super::*;

pub(super) struct HeaderParts {
    pub(super) sidebar_toggle: gtk4::ToggleButton,
    pub(super) notes_toggle: gtk4::ToggleButton,
    pub(super) undo_button: gtk4::Button,
    pub(super) redo_button: gtk4::Button,
    pub(super) style_drop: gtk4::DropDown,
    pub(super) palette: gtk4::Box,
    pub(super) palette_choice: Rc<Cell<Option<usize>>>,
    pub(super) mode_change: crate::RebuildCell,
    pub(super) typography_button: gtk4::MenuButton,
    pub(super) zoom_out_button: gtk4::Button,
    pub(super) zoom_in_button: gtk4::Button,
    pub(super) export_button: gtk4::Button,
    pub(super) popout_button: gtk4::Button,
    pub(super) header_start: gtk4::Box,
    pub(super) header_end: gtk4::Box,
}

pub(super) fn build_header(
    has_toc: bool,
    search_toggle: &gtk4::ToggleButton,
    web_view: &webkit6::WebView,
) -> HeaderParts {
    let search_toggle = search_toggle.clone();
    let web_view = web_view.clone();
    // Sidebar toggles (Contents; Notes) — persistent Paned sidebar, not popovers, matching
    // the PDF reader's own house sidebar style (see `show_pdf_reader`'s
    // `sidebar_toggle`/`notes_toggle` pair, and CLAUDE.md's UI standard). Contents is always shown, even when the EPUB has no TOC — disabled with an
    // explanatory tooltip rather than omitted entirely, matching the PDF reader's own fix
    // for the same discoverability problem (a permanently-hidden button was mistaken for a
    // removed one).
    let sidebar_toggle = gtk4::ToggleButton::new();
    crate::set_icon_with_fallback(
        &sidebar_toggle,
        &[
            "sidebar-show-symbolic",
            "view-sidebar-symbolic",
            "sidebar-expand-left-symbolic",
            "view-list-symbolic",
        ],
    );
    if !has_toc {
        sidebar_toggle.set_sensitive(false);
        sidebar_toggle.set_tooltip_text(Some("This EPUB has no table of contents"));
    } else {
        sidebar_toggle.set_tooltip_text(Some("Show the table of contents"));
    }
    let notes_toggle = gtk4::ToggleButton::new();
    crate::named_toggle(&notes_toggle, "Notes");
    notes_toggle.set_tooltip_text(Some("Notes and highlights, in a panel beside the book"));

    // Undo/redo: same snapshot-based idiom as the PDF reader (see `EpubReaderState`'s
    // `undo_stack`/`redo_stack` and `push_epub_undo_snapshot`).
    let undo_button = gtk4::Button::from_icon_name("edit-undo-symbolic");
    undo_button.set_tooltip_text(Some("Undo (Ctrl+Z)"));
    undo_button.set_sensitive(false);
    let redo_button = gtk4::Button::from_icon_name("edit-redo-symbolic");
    redo_button.set_tooltip_text(Some("Redo (Ctrl+Shift+Z)"));
    redo_button.set_sensitive(false);

    // The PDF reader's palette: A selects text (and offers what to do with it); a colour makes
    // each selection a mark at once, of the kind the style drop-down picks.
    let style_labels: Vec<&str> = MARK_KIND_OPTIONS[..3].iter().map(|(l, _)| *l).collect();
    let style_drop = gtk4::DropDown::from_strings(&style_labels);
    style_drop.set_tooltip_text(Some("What kind of mark a selection makes"));
    style_drop.set_sensitive(false);
    let palette_choice: Rc<Cell<Option<usize>>> = Rc::new(Cell::new(None));
    let mode_change: crate::RebuildCell = Rc::new(RefCell::new(None));
    let palette = {
        let palette_choice = palette_choice.clone();
        let mode_change = mode_change.clone();
        crate::palette::palette_widget(true, None, move |choice| {
            palette_choice.set(choice);
            if let Some(f) = mode_change.borrow().as_ref() {
                f();
            }
        })
    };

    // Size, font, theme, spacing and column width come from the shared reading typography (the
    // same panel and saved settings as the PDF Reading mode). The text-size buttons and
    // Ctrl+plus/minus step its size; the page is restyled through a `WebKitUserStyleSheet` at
    // `UserStyleLevel::User` — the highest-priority stylesheet WebKit has, so it overrides the
    // EPUB's own CSS — registered once on the view's `UserContentManager` and left in place across
    // chapter navigation, rather than re-injected via JS on every `load-changed`. Text size is the
    // view's text-only zoom.
    let zoom_out_button = gtk4::Button::from_icon_name("zoom-out-symbolic");
    zoom_out_button.add_css_class("flat");
    zoom_out_button.set_tooltip_text(Some("Smaller text"));
    let zoom_in_button = gtk4::Button::from_icon_name("zoom-in-symbolic");
    zoom_in_button.add_css_class("flat");
    zoom_in_button.set_tooltip_text(Some("Larger text"));
    zoom_out_button.connect_clicked(|_| {
        crate::typography::shared().update(|t| t.size -= 0.1);
    });
    zoom_in_button.connect_clicked(|_| {
        crate::typography::shared().update(|t| t.size += 0.1);
    });
    let typography_button = crate::typography::button();
    {
        let weak = web_view.downgrade();
        crate::typography::shared().watch(move |t| {
            if let Some(web_view) = weak.upgrade() {
                apply_epub_style(&web_view, t);
                web_view.set_zoom_level(t.size);
            }
        });
    }

    let export_button = gtk4::Button::from_icon_name("document-save-symbolic");
    export_button.add_css_class("flat");
    export_button.set_tooltip_text(Some("Export notes & highlights…"));

    // Moves this tab out of the shared "Reader" window into its own standalone one — the
    // only way to detach a tab (see `reader_host`'s module doc for why there's no drag-out-
    // of-the-bar gesture too).
    let popout_button = gtk4::Button::from_icon_name("window-new-symbolic");
    popout_button.add_css_class("flat");
    popout_button.set_tooltip_text(Some("Open in a new window"));

    // Visual order, left to right, in the shared host header: Contents, Search, Undo, Redo
    // (start) … chapter nav (centre) … View, colour palette, mark style (end, View prepended
    // in `mod.rs`); export and new window are rows in the window's ≡ menu. Built as plain boxes
    // and handed to
    // `reader_host::set_tab_header` below instead of packed directly (see the comment above
    // `let prev` for why).
    let header_start = gtk4::Box::new(Orientation::Horizontal, 6);
    header_start.append(&sidebar_toggle);
    header_start.append(&search_toggle);
    header_start.append(&undo_button);
    header_start.append(&redo_button);
    let header_end = gtk4::Box::new(Orientation::Horizontal, 6);
    header_end.append(&palette);
    header_end.append(&style_drop);

    HeaderParts {
        sidebar_toggle,
        notes_toggle,
        undo_button,
        redo_button,
        style_drop,
        palette: palette.clone(),
        palette_choice,
        mode_change,
        typography_button,
        zoom_out_button,
        zoom_in_button,
        export_button,
        popout_button,
        header_start,
        header_end,
    }
}
