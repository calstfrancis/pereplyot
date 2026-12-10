//! Preferences: every app-wide setting, on four pages. Settings that belong to one document stay in
//! its Document details. Everything is written through `widgets.config`, the copy the rest of the
//! app saves, so a later save elsewhere can't put an old value back.

use std::cell::RefCell;
use std::rc::Rc;

use glib::variant::ToVariant;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

use crate::ui::Widgets;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Appearance,
    Reading,
    Citations,
    Files,
}

impl Page {
    fn name(self) -> &'static str {
        match self {
            Page::Appearance => "appearance",
            Page::Reading => "reading",
            Page::Citations => "citations",
            Page::Files => "files",
        }
    }
}

fn page(name: &str, title: &str, icon: &str) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    page.set_name(Some(name));
    page.set_title(title);
    page.set_icon_name(Some(icon));
    page
}

fn edit_config(widgets: &Widgets, change: impl FnOnce(&mut crate::config::Config)) {
    let mut config = widgets.config.borrow_mut();
    change(&mut config);
    config.save();
}

/// A row with a button that closes Preferences and runs a `win.*` action, for settings that have
/// a window of their own.
fn opens(
    window: &adw::PreferencesWindow,
    widgets: &Rc<Widgets>,
    title: &str,
    subtitle: &str,
    button: &str,
    action: &'static str,
) -> adw::ActionRow {
    let row = adw::ActionRow::new();
    row.set_title(title);
    row.set_subtitle(subtitle);
    let open = gtk4::Button::with_label(button);
    open.set_valign(gtk4::Align::Center);
    row.add_suffix(&open);
    row.set_activatable_widget(Some(&open));
    let (window, main) = (window.clone(), widgets.window.clone());
    open.connect_clicked(move |_| {
        window.close();
        gio::prelude::ActionGroupExt::activate_action(&main, action, None);
    });
    row
}

/// Opens Preferences on `page`, over `parent` (the main window when `None`).
pub fn show(widgets: &Rc<Widgets>, parent: Option<&gtk4::Window>, page: Page) {
    let main: gtk4::Window = widgets.window.clone().upcast();
    let window = adw::PreferencesWindow::builder()
        .title("Preferences")
        .transient_for(parent.unwrap_or(&main))
        .modal(true)
        .default_width(640)
        .default_height(680)
        .build();
    window.add(&appearance(widgets));
    window.add(&reading(widgets, &window));
    window.add(&citations(widgets));
    window.add(&files(widgets, &window));
    window.set_visible_page_name(page.name());
    window.present();
}

fn appearance(widgets: &Rc<Widgets>) -> adw::PreferencesPage {
    let page = page(
        Page::Appearance.name(),
        "Appearance",
        "preferences-desktop-appearance-symbolic",
    );

    let style = adw::PreferencesGroup::new();
    let theme = adw::ComboRow::new();
    theme.set_title("Style");
    theme.set_subtitle("System follows your desktop's light or dark setting");
    theme.set_model(Some(&gtk4::StringList::new(&["System", "Light", "Dark"])));
    const THEMES: [&str; 3] = ["system", "light", "dark"];
    let current = widgets.config.borrow().theme.clone();
    theme.set_selected(THEMES.iter().position(|t| *t == current).unwrap_or(0) as u32);
    {
        let main = widgets.window.clone();
        theme.connect_selected_notify(move |row| {
            let name = THEMES[(row.selected() as usize).min(2)];
            gio::prelude::ActionGroupExt::activate_action(&main, "theme", Some(&name.to_variant()));
        });
    }
    style.add(&theme);
    page.add(&style);

    let colours = crate::ui::highlight_labels::group(widgets.config.clone());
    let textures = adw::SwitchRow::new();
    textures.set_title("Textures on highlights");
    textures.set_subtitle(
        "Each colour also gets its own hatching or dots, so they can be told apart without colour",
    );
    textures.set_active(widgets.config.borrow().patterns);
    {
        let widgets = widgets.clone();
        textures.connect_active_notify(move |row| {
            let on = row.is_active();
            edit_config(&widgets, |c| c.patterns = on);
            fond_read_gtk::palette::set_patterns(on);
        });
    }
    colours.add(&textures);
    page.add(&colours);
    page
}

fn reading(widgets: &Rc<Widgets>, window: &adw::PreferencesWindow) -> adw::PreferencesPage {
    let page = page(
        Page::Reading.name(),
        "Reading",
        "x-office-document-symbolic",
    );

    let library = adw::PreferencesGroup::new();
    library.set_title("Coming back to what you read");
    let resurface = adw::SwitchRow::new();
    resurface.set_title("Resurface highlights");
    resurface.set_subtitle(
        "Show a few highlights from past reading on the Library page, a different few each day",
    );
    resurface.set_active(widgets.config.borrow().resurface);
    {
        let widgets = widgets.clone();
        resurface.connect_active_notify(move |row| {
            let on = row.is_active();
            edit_config(&widgets, |c| c.resurface = on);
            crate::ui::resurface::refresh(&widgets, &widgets.resurface_strip);
        });
    }
    library.add(&resurface);
    let review_on = widgets.config.borrow().review;
    library.add(&opens(
        window,
        widgets,
        "Spaced review",
        if review_on {
            "On: notes tagged #remember come back to you to recall"
        } else {
            "Off. Turn it on in the Review window"
        },
        "Open Review…",
        "review",
    ));
    page.add(&library);

    page.add(&crate::ui::ocr_languages::group(window));
    page
}

fn citations(widgets: &Rc<Widgets>) -> adw::PreferencesPage {
    let page = page(
        Page::Citations.name(),
        "Citations",
        "accessories-dictionary-symbolic",
    );

    let style_group = adw::PreferencesGroup::new();
    style_group.set_title("Citation style");
    style_group.set_description(Some(
        "Used by Copy as footnote and Copy as reference, and by exports, for every document.",
    ));
    let styles = crate::cite::styles();
    let style = adw::ComboRow::new();
    style.set_title("Style");
    let labels: Vec<&str> = styles.iter().map(|s| s.label.as_str()).collect();
    style.set_model(Some(&gtk4::StringList::new(&labels)));
    style.set_enable_search(true);
    let current = widgets.config.borrow().citation_style.clone();
    style.set_selected(styles.iter().position(|s| s.name == current).unwrap_or(0) as u32);
    {
        let widgets = widgets.clone();
        style.connect_selected_notify(move |row| {
            if let Some(chosen) = styles.get(row.selected() as usize) {
                edit_config(&widgets, |c| c.citation_style = chosen.name.clone());
            }
        });
    }
    style_group.add(&style);
    page.add(&style_group);

    let online = adw::PreferencesGroup::new();
    online.set_title("Looking up a document's details");
    let never = adw::SwitchRow::new();
    never.set_title("Never look details up online");
    never.set_subtitle(
        "Hides Look up in Document details, which fills empty fields from a DOI, arXiv id or ISBN \
         by asking CrossRef, arXiv or Open Library",
    );
    never.set_active(widgets.config.borrow().never_online);
    {
        let widgets = widgets.clone();
        never.connect_active_notify(move |row| {
            let on = row.is_active();
            edit_config(&widgets, |c| c.never_online = on);
        });
    }
    online.add(&never);
    page.add(&online);

    page.add(&lookup_sites(widgets));
    page
}

/// The site rows on show, by name.
type Sites = Rc<RefCell<Vec<(String, adw::ActionRow)>>>;

fn site_row(
    widgets: &Rc<Widgets>,
    group: &adw::PreferencesGroup,
    rows: &Sites,
    name: &str,
    url: &str,
) {
    let row = adw::ActionRow::new();
    row.set_title(&glib::markup_escape_text(name));
    row.set_subtitle(&glib::markup_escape_text(url));
    let remove = gtk4::Button::from_icon_name("user-trash-symbolic");
    remove.add_css_class("flat");
    remove.set_valign(gtk4::Align::Center);
    remove.set_tooltip_text(Some("Remove"));
    remove.update_property(&[gtk4::accessible::Property::Label(&format!("Remove {name}"))]);
    row.add_suffix(&remove);
    {
        let (widgets, group, rows, row, name) = (
            widgets.clone(),
            group.clone(),
            rows.clone(),
            row.clone(),
            name.to_string(),
        );
        remove.connect_clicked(move |_| {
            edit_config(&widgets, |c| c.lookup_templates.retain(|(n, _)| *n != name));
            group.remove(&row);
            rows.borrow_mut().retain(|(_, r)| r != &row);
        });
    }
    group.add(&row);
    rows.borrow_mut().push((name.to_string(), row));
}

/// Whether `url` can be a look-up site: a web address with `{q}` where the words go.
pub fn valid_site(url: &str) -> bool {
    let url = url.trim();
    (url.starts_with("https://") || url.starts_with("http://")) && url.contains("{q}")
}

fn lookup_sites(widgets: &Rc<Widgets>) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::new();
    group.set_title("Look-up sites");
    group.set_description(Some(
        "Offered by Look up… when you select words. Each opens in your browser with the words where \
         {q} is in its address.",
    ));
    let rows: Sites = Rc::new(RefCell::new(Vec::new()));
    for (name, url) in widgets.config.borrow().lookup_templates.clone() {
        site_row(widgets, &group, &rows, &name, &url);
    }

    let restore = gtk4::Button::with_label("Restore");
    restore.add_css_class("flat");
    restore.set_valign(gtk4::Align::Center);
    restore.set_tooltip_text(Some("Put back the sites Pereplyot started with"));
    {
        let (widgets, group, rows) = (widgets.clone(), group.clone(), rows.clone());
        restore.connect_clicked(move |_| {
            for (_, row) in rows.borrow_mut().drain(..) {
                group.remove(&row);
            }
            let defaults = crate::config::Config::default().lookup_templates;
            edit_config(&widgets, |c| c.lookup_templates = defaults.clone());
            for (name, url) in defaults {
                site_row(&widgets, &group, &rows, &name, &url);
            }
        });
    }
    group.set_header_suffix(Some(&restore));

    let adder = adw::ExpanderRow::new();
    adder.set_title("Add a site…");
    let name = adw::EntryRow::new();
    name.set_title("Name");
    let address = adw::EntryRow::new();
    address.set_title("Address, with {q} for the words");
    let add = gtk4::Button::with_label("Add");
    add.add_css_class("suggested-action");
    add.set_valign(gtk4::Align::Center);
    add.set_sensitive(false);
    address.add_suffix(&add);
    adder.add_row(&name);
    adder.add_row(&address);
    let check = {
        let (name, address, add) = (name.clone(), address.clone(), add.clone());
        move || {
            add.set_sensitive(!name.text().trim().is_empty() && valid_site(&address.text()));
        }
    };
    {
        let check = check.clone();
        name.connect_changed(move |_| check());
    }
    address.connect_changed(move |_| check());
    {
        let (widgets, group, rows, name, address, adder) = (
            widgets.clone(),
            group.clone(),
            rows.clone(),
            name.clone(),
            address.clone(),
            adder.clone(),
        );
        add.connect_clicked(move |_| {
            let (n, u) = (
                name.text().trim().to_string(),
                address.text().trim().to_string(),
            );
            if n.is_empty() || !valid_site(&u) {
                return;
            }
            edit_config(&widgets, |c| {
                c.lookup_templates.retain(|(existing, _)| *existing != n);
                c.lookup_templates.push((n.clone(), u.clone()));
            });
            rows.borrow_mut().retain(|(existing, row)| {
                if *existing == n {
                    group.remove(row);
                }
                *existing != n
            });
            // Keep the adder last: take it out, add the site, put it back.
            group.remove(&adder);
            site_row(&widgets, &group, &rows, &n, &u);
            group.add(&adder);
            name.set_text("");
            address.set_text("");
            adder.set_expanded(false);
        });
    }
    group.add(&adder);
    group
}

fn files(widgets: &Rc<Widgets>, window: &adw::PreferencesWindow) -> adw::PreferencesPage {
    let page = page(Page::Files.name(), "Files", "folder-symbolic");
    page.add(&crate::ui::markdown_notes::group(widgets, window));
    let backup = adw::PreferencesGroup::new();
    backup.set_title("Backup and sync");
    backup.add(&opens(
        window,
        widgets,
        "Backup and sync",
        "Daily copies of your notes, and reading on more than one computer",
        "Open…",
        "backup",
    ));
    page.add(&backup);
    page
}

#[cfg(test)]
mod tests {
    use super::valid_site;

    #[test]
    fn a_site_needs_a_web_address_and_a_place_for_the_words() {
        assert!(valid_site("https://example.org/search?q={q}"));
        assert!(valid_site("  http://example.org/{q}  "));
        assert!(!valid_site("https://example.org/search"));
        assert!(!valid_site("example.org/{q}"));
        assert!(!valid_site("file:///etc/{q}"));
        assert!(!valid_site(""));
    }
}
