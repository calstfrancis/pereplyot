//! Which languages scanned pages are read in. English is bundled; others are added by the user
//! from a Tesseract language file they have downloaded themselves, and nothing is ever fetched
//! on their behalf.

use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

use fond_read_gtk::reflow::ocr;

fn language_row(code: &str, on: bool) -> adw::SwitchRow {
    let row = adw::SwitchRow::new();
    row.set_title(code);
    row.set_subtitle("Added by you");
    row.set_active(on);
    let code = code.to_string();
    row.connect_active_notify(move |r| {
        let mut now = ocr::chosen_languages();
        now.retain(|c| *c != code);
        if r.is_active() {
            now.push(code.clone());
        }
        ocr::choose_languages(&now);
    });
    row
}

/// The languages as switches, with "Add…" (a language file) in the group's header; `window` is
/// what the file chooser and any error belong to.
pub fn group(window: &impl IsA<gtk4::Window>) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::new();
    group.set_title("Reading scanned pages");
    group.set_description(Some(
        "English is built in. To read another language, download its Tesseract language file \
         yourself (for example fra.traineddata from the tessdata_fast project on GitHub) and add \
         it here. Nothing is downloaded for you. Pages already recognised stay as they were; open \
         a scan and choose Recognise text to read it again.",
    ));
    let english = adw::SwitchRow::new();
    english.set_title("English");
    english.set_subtitle("Built in");
    english.set_active(true);
    english.set_sensitive(false);
    group.add(&english);
    let chosen = ocr::chosen_languages();
    let added = ocr::added_languages();
    for code in &added {
        group.add(&language_row(code, chosen.contains(code)));
    }
    let shown = std::rc::Rc::new(std::cell::RefCell::new(added));

    let add = gtk4::Button::new();
    let content = adw::ButtonContent::new();
    content.set_icon_name("list-add-symbolic");
    content.set_label("Add…");
    add.set_child(Some(&content));
    add.set_tooltip_text(Some("Add a Tesseract language file"));
    add.update_property(&[gtk4::accessible::Property::Label("Add a language file")]);
    add.add_css_class("flat");
    add.set_valign(gtk4::Align::Center);
    {
        let window = window.as_ref().clone();
        let group = group.clone();
        add.connect_clicked(move |_| {
            let filter = gtk4::FileFilter::new();
            filter.add_pattern("*.traineddata");
            filter.set_name(Some("Tesseract language files"));
            let filters = gio::ListStore::new::<gtk4::FileFilter>();
            filters.append(&filter);
            let dialog = gtk4::FileDialog::builder()
                .title("Add a Tesseract language file")
                .filters(&filters)
                .build();
            let (window, group, shown) = (window.clone(), group.clone(), shown.clone());
            dialog.open(
                Some(&window.clone()),
                gio::Cancellable::NONE,
                move |result| {
                    let Some(path) = result.ok().and_then(|f| f.path()) else {
                        return;
                    };
                    match ocr::add_language_file(&path) {
                        Ok(code) => {
                            let mut now = ocr::chosen_languages();
                            if !now.contains(&code) {
                                now.push(code.clone());
                            }
                            ocr::choose_languages(&now);
                            if !shown.borrow().contains(&code) {
                                group.add(&language_row(&code, true));
                                shown.borrow_mut().push(code);
                            }
                        }
                        Err(e) => {
                            let dialog = adw::MessageDialog::new(
                                Some(&window),
                                Some("Couldn't add it"),
                                Some(&e),
                            );
                            dialog.add_response("ok", "OK");
                            dialog.present();
                        }
                    }
                },
            );
        });
    }
    group.set_header_suffix(Some(&add));
    group
}
