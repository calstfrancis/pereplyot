use super::*;

pub(super) struct ToolButtonsParts {
    pub(super) zoom_out: gtk4::Button,
    pub(super) zoom_in: gtk4::Button,
    pub(super) zoom_fit_width: gtk4::Button,
    pub(super) zoom_fit_page: gtk4::Button,
    pub(super) zoom_fit_menu: gtk4::MenuButton,
    pub(super) rotate_button: gtk4::Button,
    pub(super) invert_button: gtk4::ToggleButton,
    pub(super) note_button: gtk4::Button,
    pub(super) page_num_button: gtk4::Button,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_tool_buttons(
    nav: &gtk4::Box,
    bookmark_button: &gtk4::Button,
) -> ToolButtonsParts {
    let nav = nav.clone();
    let bookmark_button = bookmark_button.clone();
    nav.append(&bookmark_button);

    let zoom_out = gtk4::Button::from_icon_name("zoom-out-symbolic");
    zoom_out.add_css_class("flat");
    zoom_out.set_tooltip_text(Some("Zoom out"));
    let zoom_in = gtk4::Button::from_icon_name("zoom-in-symbolic");
    zoom_in.add_css_class("flat");
    zoom_in.set_tooltip_text(Some("Zoom in"));
    // Fit width and Fit page share one menu button: Fit width used to borrow the Fullscreen icon
    // for want of one of its own. The two buttons stay as the click targets keys and Ctrl+K press.
    let zoom_fit_width = gtk4::Button::new();
    let zoom_fit_page = gtk4::Button::new();
    let zoom_fit_menu = gtk4::MenuButton::new();
    zoom_fit_menu.set_icon_name("zoom-fit-best-symbolic");
    zoom_fit_menu.add_css_class("flat");
    zoom_fit_menu.set_tooltip_text(Some("Fit width or fit page"));
    zoom_fit_menu.update_property(&[gtk4::accessible::Property::Label("Fit width or fit page")]);
    {
        let rows = gtk4::Box::new(Orientation::Vertical, 2);
        rows.set_margin_top(6);
        rows.set_margin_bottom(6);
        rows.set_margin_start(6);
        rows.set_margin_end(6);
        let popover = gtk4::Popover::new();
        for (label, target) in [
            ("Fit width (Ctrl+0)", zoom_fit_width.clone()),
            ("Fit page", zoom_fit_page.clone()),
        ] {
            let row = popover_button(label, false);
            let popover = popover.clone();
            row.connect_clicked(move |_| {
                popover.popdown();
                target.emit_clicked();
            });
            rows.append(&row);
        }
        popover.set_child(Some(&rows));
        zoom_fit_menu.set_popover(Some(&popover));
    }

    // View-only rotation — see `ReaderState::rotation`'s doc comment for why this is
    // single-page-mode only (disabled below whenever Continuous or Two-page is active).
    let rotate_button = gtk4::Button::from_icon_name("object-rotate-right-symbolic");
    rotate_button.add_css_class("flat");
    rotate_button.set_tooltip_text(Some("Rotate page 90°"));

    let invert_button = gtk4::ToggleButton::new();
    // Not the moon: that reads as the app's dark theme, and this cycles the page's own colours.
    crate::set_icon_with_fallback(
        &invert_button,
        &[
            "display-brightness-symbolic",
            "weather-clear-night-symbolic",
        ],
    );
    invert_button.add_css_class("flat");
    invert_button.set_tooltip_text(Some(Tone::Normal.tooltip()));

    let note_button = gtk4::Button::with_label("Note…");
    note_button.set_tooltip_text(Some("Add a marginal note on the current page"));

    // Opens the page-numbering dialog; also reached from the page counter in the status bar.
    let page_num_button = gtk4::Button::with_label("Page #…");
    page_num_button.set_tooltip_text(Some("Set the page numbers printed in this document"));
    ToolButtonsParts {
        zoom_out,
        zoom_in,
        zoom_fit_width,
        zoom_fit_page,
        zoom_fit_menu,
        rotate_button,
        invert_button,
        note_button,
        page_num_button,
    }
}
