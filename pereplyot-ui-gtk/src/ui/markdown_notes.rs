//! Keeping a Markdown file of each document's notes in a folder (an Obsidian or Logseq vault, say),
//! rewritten whenever the notes change. Off until a folder is chosen.

use std::rc::Rc;

use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

use crate::ui::Widgets;

fn write_all(window: &adw::PreferencesWindow) {
    let window = window.clone();
    glib::spawn_future_local(async move {
        let n = gio::spawn_blocking(crate::reader_host::write_all_markdown)
            .await
            .unwrap_or(0);
        window.add_toast(adw::Toast::new(&format!(
            "Wrote notes for {n} document{}",
            if n == 1 { "" } else { "s" }
        )));
    });
}

/// The folder as a row — off, or where the files go — with choose / turn off / write now beside
/// it.
pub fn group(widgets: &Rc<Widgets>, window: &adw::PreferencesWindow) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::new();
    group.set_title("Markdown notes");
    group.set_description(Some(
        "One Markdown file per document in a folder of your choice, such as an Obsidian or Logseq \
         vault. Each highlight is a quote with a block id (^annot-…) and a link that opens the \
         passage here. The files are rewritten whenever the notes change, so edit your notes in \
         Pereplyot, not in the files.",
    ));
    let row = adw::ActionRow::new();
    row.set_title("Folder");
    row.set_subtitle_selectable(true);
    let choose = gtk4::Button::new();
    choose.set_valign(gtk4::Align::Center);
    let off = gtk4::Button::with_label("Turn off");
    off.set_valign(gtk4::Align::Center);
    off.add_css_class("flat");
    let now = gtk4::Button::with_label("Write all now");
    now.set_valign(gtk4::Align::Center);
    now.add_css_class("flat");
    row.add_suffix(&now);
    row.add_suffix(&off);
    row.add_suffix(&choose);
    group.add(&row);

    let show_state: Rc<dyn Fn()> = {
        let (widgets, row, choose, off, now) = (
            widgets.clone(),
            row.clone(),
            choose.clone(),
            off.clone(),
            now.clone(),
        );
        Rc::new(move || {
            let folder = widgets.config.borrow().markdown_folder.clone();
            let on = !folder.is_empty();
            row.set_subtitle(if on { &folder } else { "Off" });
            choose.set_label(if on { "Change…" } else { "Choose…" });
            off.set_visible(on);
            now.set_visible(on);
        })
    };
    show_state();
    {
        let (widgets, window, show_state) = (widgets.clone(), window.clone(), show_state.clone());
        choose.connect_clicked(move |_| {
            let dialog = gtk4::FileDialog::builder()
                .title("Folder for Markdown notes")
                .build();
            let (widgets, show_state, toaster) =
                (widgets.clone(), show_state.clone(), window.clone());
            dialog.select_folder(Some(&window), gio::Cancellable::NONE, move |result| {
                let Some(path) = result.ok().and_then(|f| f.path()) else {
                    return;
                };
                {
                    let mut config = widgets.config.borrow_mut();
                    config.markdown_folder = path.to_string_lossy().into_owned();
                    config.save();
                }
                show_state();
                write_all(&toaster);
            });
        });
    }
    {
        let (widgets, show_state) = (widgets.clone(), show_state.clone());
        off.connect_clicked(move |_| {
            {
                let mut config = widgets.config.borrow_mut();
                config.markdown_folder.clear();
                config.save();
            }
            show_state();
        });
    }
    {
        let window = window.clone();
        now.connect_clicked(move |_| write_all(&window));
    }
    group
}
