//! The Backup window (backups, and keeping the data in a sync folder), the Earlier versions
//! window, and the daily automatic backup.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

use crate::backup;
use crate::config::Config;
use crate::notes_versions;
use crate::sync_folder::{self, State};
use crate::sync_places::{self, Place};
use crate::ui::{toast, Widgets};

fn when(time: i64) -> String {
    chrono::DateTime::from_timestamp(time, 0)
        .unwrap_or_default()
        .with_timezone(&chrono::Local)
        .format("%-d %b %Y, %H:%M")
        .to_string()
}

fn page_box() -> gtk4::Box {
    let page = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    page.set_margin_top(12);
    page.set_margin_bottom(16);
    page.set_margin_start(12);
    page.set_margin_end(12);
    page
}

fn dialog_window(parent: &impl IsA<gtk4::Window>, title: &str, height: i32) -> adw::Window {
    adw::Window::builder()
        .title(title)
        .transient_for(parent)
        .modal(true)
        .default_width(500)
        .default_height(height)
        .build()
}

fn wrapped(text: &str) -> gtk4::Label {
    let l = gtk4::Label::new(Some(text));
    l.set_wrap(true);
    l.set_xalign(0.0);
    l
}

fn confirm(
    parent: &impl IsA<gtk4::Window>,
    heading: &str,
    body: &str,
    yes: &str,
    then: impl Fn() + 'static,
) {
    let dialog = adw::MessageDialog::new(Some(parent), Some(heading), Some(body));
    dialog.add_responses(&[("cancel", "Cancel"), ("yes", yes)]);
    dialog.set_response_appearance("yes", adw::ResponseAppearance::Suggested);
    dialog.set_close_response("cancel");
    dialog.connect_response(None, move |_, id| {
        if id == "yes" {
            then();
        }
    });
    dialog.present();
}

thread_local! {
    static RUNNING: Cell<bool> = const { Cell::new(false) };
    static WARNED: Cell<bool> = const { Cell::new(false) };
    static FAILED: RefCell<Option<String>> = const { RefCell::new(None) };
    static STATUS: RefCell<Option<gtk4::Button>> = const { RefCell::new(None) };
}

fn ago(time: i64) -> String {
    let secs = fond_read_gtk::versions::now() - time;
    match secs {
        s if s < 90 => "just now".into(),
        s if s < 90 * 60 => format!("{} minutes ago", (s + 30) / 60),
        s if s < 36 * 60 * 60 => format!("{} hours ago", (s + 1800) / 3600),
        _ => format!("on {}", when(time)),
    }
}

fn is_linked() -> bool {
    matches!(sync_folder::state(), State::Linked(_))
}

/// The status-bar caption: shown only when the notes are on this computer alone, or the last
/// automatic backup failed.
pub fn attach_status(button: &gtk4::Button, widgets: &Rc<Widgets>) {
    button.add_css_class("flat");
    button.add_css_class("caption");
    let w = widgets.clone();
    button.connect_clicked(move |_| show_backup(&w));
    STATUS.with(|s| *s.borrow_mut() = Some(button.clone()));
    refresh_status();
}

fn refresh_status() {
    let unprotected = Config::load().backup_folder.is_empty() && !is_linked();
    let failed = FAILED.with(|f| f.borrow().clone());
    STATUS.with(|s| {
        let Some(button) = &*s.borrow() else { return };
        let shown = match (failed, unprotected) {
            (Some(e), _) => Some(("Backup failed", e)),
            (None, true) => Some((
                "Not backed up",
                "Your notes are only on this computer. Click to keep a copy somewhere else."
                    .to_string(),
            )),
            _ => None,
        };
        button.set_visible(shown.is_some());
        if let Some((label, tip)) = shown {
            button.set_label(label);
            button.set_tooltip_text(Some(&tip));
        }
    });
}

/// Back up to the chosen folder off the main thread; `done` gets the outcome, or `None` if a
/// backup was already running or none was due.
fn run_backup(
    dest: PathBuf,
    only_if_due: bool,
    done: impl FnOnce(Option<Result<backup::Backup, String>>) + 'static,
) {
    if RUNNING.with(|r| r.replace(true)) {
        done(None);
        return;
    }
    let data = backup::data_dir();
    glib::spawn_future_local(async move {
        let result = gio::spawn_blocking(move || {
            let now = fond_read_gtk::versions::now();
            if only_if_due && !backup::due(&dest, now) {
                return None;
            }
            Some(backup::back_up(&data, &dest, now))
        })
        .await
        .unwrap_or_else(|_| Some(Err("Backup failed unexpectedly".into())));
        RUNNING.with(|r| r.set(false));
        match &result {
            Some(Ok(_)) => FAILED.with(|f| *f.borrow_mut() = None),
            Some(Err(e)) => FAILED.with(|f| *f.borrow_mut() = Some(e.clone())),
            None => {}
        }
        refresh_status();
        done(result);
    });
}

/// Check now and every hour whether a daily backup is due, and merge any conflict copies a
/// sync client has left.
pub fn start_automatic(widgets: &Rc<Widgets>) {
    let check = {
        let widgets = widgets.clone();
        move || {
            if is_linked() {
                glib::spawn_future_local(async {
                    let _ = gio::spawn_blocking(|| {
                        sync_folder::resolve_conflicts(&crate::paths::data_dir())
                    })
                    .await;
                });
            }
            let folder = Config::load().backup_folder;
            if folder.is_empty() {
                return;
            }
            let widgets = widgets.clone();
            run_backup(PathBuf::from(&folder), true, move |outcome| {
                if let Some(Err(e)) = outcome {
                    if !WARNED.with(|w| w.replace(true)) {
                        toast(
                            &widgets,
                            &format!("Automatic backup to {folder} failed: {e}"),
                        );
                    }
                }
            });
        }
    };
    let first = check.clone();
    glib::timeout_add_seconds_local_once(20, first);
    glib::timeout_add_seconds_local(60 * 60, move || {
        check();
        glib::ControlFlow::Continue
    });
}

struct Ctx {
    widgets: Rc<Widgets>,
    window: adw::Window,
    toasts: adw::ToastOverlay,
    places: Vec<Place>,
}

pub fn show_backup(widgets: &Rc<Widgets>) {
    let window = dialog_window(&widgets.window, "Backup and sync", 640);
    let toasts = adw::ToastOverlay::new();
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());
    toolbar.set_content(Some(&toasts));
    window.set_content(Some(&toolbar));
    window.present();
    let widgets = widgets.clone();
    glib::spawn_future_local(async move {
        // A stalled FUSE mount (pCloud, a dead network share) can block the folder checks.
        let places = gio::spawn_blocking(sync_places::detect)
            .await
            .unwrap_or_default();
        fill(&Rc::new(Ctx {
            widgets,
            window,
            toasts,
            places,
        }));
    });
}

fn place_row(
    title: &str,
    subtitle: &str,
    icon: &str,
    action: impl Fn() + 'static,
) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(glib::markup_escape_text(title).as_str())
        .subtitle(glib::markup_escape_text(subtitle).as_str())
        .activatable(true)
        .build();
    row.add_prefix(&gtk4::Image::from_icon_name(icon));
    row.add_suffix(&gtk4::Image::from_icon_name("go-next-symbolic"));
    crate::ui::on_open(row.upcast_ref(), action);
    row
}

fn home_path(path: &std::path::Path) -> String {
    let home = glib::home_dir();
    match path.strip_prefix(&home) {
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => path.display().to_string(),
    }
}

fn choose_folder(c: &Rc<Ctx>, title: &str, then: impl Fn(PathBuf) + 'static) {
    let dialog = gtk4::FileDialog::builder().title(title).build();
    dialog.select_folder(Some(&c.window), gio::Cancellable::NONE, move |result| {
        if let Some(path) = result.ok().and_then(|f| f.path()) {
            then(path);
        }
    });
}

fn fill(c: &Rc<Ctx>) {
    let folder = Config::load().backup_folder;
    let page = adw::PreferencesPage::new();

    let top = adw::PreferencesGroup::new();
    let status = adw::ActionRow::new();
    status.set_subtitle_lines(3);
    top.add(&status);
    page.add(&top);

    if folder.is_empty() {
        status.set_title("Not backed up yet");
        status.set_subtitle(
            "Choose a place below and Pereplyot copies your notes, highlights, bookmarks, \
             notebooks and Library there once a day. Nothing else to set up.",
        );
        let group = adw::PreferencesGroup::new();
        group.set_title("Keep a copy in");
        group.set_description(Some(
            "A folder your sync app shares, or a backup drive, takes the copies off this computer.",
        ));
        for place in &c.places {
            let (c2, dest) = (c.clone(), place.path.join("Pereplyot backups"));
            group.add(&place_row(
                &place.name,
                &home_path(&place.path),
                "folder-remote-symbolic",
                move || start_backups(&c2, dest.clone()),
            ));
        }
        let c2 = c.clone();
        group.add(&place_row(
            "Another folder or drive…",
            "",
            "folder-symbolic",
            move || {
                let c3 = c2.clone();
                choose_folder(&c2, "Folder for backups", move |p| start_backups(&c3, p));
            },
        ));
        page.add(&group);
    } else {
        let dest = PathBuf::from(&folder);
        let place = sync_places::describe(&dest, &c.places);
        status.set_title("Backed up");
        status.set_subtitle(&format!(
            "Every day, to {place}. The last {} are kept.",
            backup::KEEP
        ));
        if let Some(e) = FAILED.with(|f| f.borrow().clone()) {
            status.set_title("The last backup failed");
            status.set_subtitle(&e);
        }
        let now = gtk4::Button::with_label("Back up now");
        now.set_valign(gtk4::Align::Center);
        {
            let c = c.clone();
            now.connect_clicked(move |b| {
                b.set_sensitive(false);
                back_up_now(&c);
            });
        }
        status.add_suffix(&now);
        {
            let (status, dest, place) = (status.clone(), dest.clone(), place.clone());
            glib::spawn_future_local(async move {
                let newest = gio::spawn_blocking(move || backup::list(&dest).into_iter().next())
                    .await
                    .ok()
                    .flatten();
                if FAILED.with(|f| f.borrow().is_some()) {
                    return;
                }
                match newest {
                    Some(b) => status.set_title(&format!("Backed up {}", ago(b.created))),
                    None => status.set_title(&format!("Not backed up to {place} yet")),
                }
            });
        }

        let group = adw::PreferencesGroup::new();
        group.set_description(Some(
            "Notes on documents opened from Kartoteka or Sputnik are kept in those apps' \
             libraries and backed up with them.",
        ));
        let c2 = c.clone();
        group.add(&place_row(
            "Restore…",
            "Bring back anything missing here. Nothing here is overwritten.",
            "document-revert-symbolic",
            move || restore_newest(&c2),
        ));
        let c2 = c.clone();
        group.add(&place_row(
            "Back up somewhere else…",
            &home_path(&dest),
            "folder-symbolic",
            move || {
                let c3 = c2.clone();
                choose_folder(&c2, "Folder for backups", move |p| start_backups(&c3, p));
            },
        ));
        let stop = adw::ActionRow::builder()
            .title("Stop backing up")
            .subtitle("Backups already made are left where they are.")
            .activatable(true)
            .build();
        {
            let c = c.clone();
            crate::ui::on_open(stop.upcast_ref(), move || {
                let mut config = Config::load();
                config.backup_folder.clear();
                config.save();
                FAILED.with(|f| *f.borrow_mut() = None);
                refresh_status();
                fill(&c);
            });
        }
        group.add(&stop);
        page.add(&group);
    }

    page.add(&sync_group(c));
    c.toasts.set_child(Some(&page));
}

fn sync_group(c: &Rc<Ctx>) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::new();
    group.set_title("Read on more than one computer");
    match sync_folder::state() {
        State::Linked(path) => {
            group.set_description(Some(
                "Do the same on your other computers and they share notes. If two change the \
                 same notes, every mark is kept and the latest edit of each wins.",
            ));
            let row = adw::ActionRow::builder()
                .title(format!(
                    "Synced through {}",
                    glib::markup_escape_text(&sync_folder_name(&path, &c.places))
                ))
                .subtitle(glib::markup_escape_text(&home_path(&path)).as_str())
                .build();
            let stop = gtk4::Button::with_label("Stop");
            stop.set_valign(gtk4::Align::Center);
            stop.set_tooltip_text(Some("Keep the notes on this computer only"));
            let c = c.clone();
            stop.connect_clicked(move |_| {
                let c2 = c.clone();
                confirm(
                    &c.window,
                    "Stop syncing?",
                    "Pereplyot takes a copy of your notes back to this computer and stops using \
                     the shared folder, which is left as it is. Pereplyot closes and opens again \
                     to finish.",
                    "Stop Syncing",
                    move || switch_data(&c2, None),
                );
            });
            row.add_suffix(&stop);
            group.add(&row);
        }
        State::Local => {
            group.set_description(Some(
                "Keep Pereplyot's notes in a folder your sync app shares, then choose the same \
                 folder on your other computers.",
            ));
            for place in &c.places {
                let (c2, name, path) = (c.clone(), place.name.clone(), place.path.clone());
                group.add(&place_row(
                    &format!("Use {}", place.name),
                    &home_path(&place.path),
                    "folder-remote-symbolic",
                    move || ask_to_sync(&c2, &name, path.clone()),
                ));
            }
            let c2 = c.clone();
            group.add(&place_row(
                "Another synced folder…",
                "",
                "folder-symbolic",
                move || {
                    let c3 = c2.clone();
                    choose_folder(&c2, "The folder your sync app shares", move |p| {
                        let name = sync_places::describe(&p, &c3.places);
                        ask_to_sync(&c3, &name, p);
                    });
                },
            ));
        }
    }
    group
}

fn sync_folder_name(path: &std::path::Path, places: &[Place]) -> String {
    match sync_places::place_of(path, places) {
        Some(p) => p.name.clone(),
        None => path
            .parent()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "a shared folder".into()),
    }
}

fn ask_to_sync(c: &Rc<Ctx>, name: &str, folder: PathBuf) {
    let c2 = c.clone();
    confirm(
        &c.window,
        &format!("Keep your notes in {name}?"),
        &format!(
            "Pereplyot copies its notes to {} and works from there. If that folder already \
             holds Pereplyot notes from another computer, the two are merged and every mark is \
             kept. Pereplyot closes and opens again to finish.",
            home_path(&folder.join("Pereplyot"))
        ),
        &format!("Use {name}"),
        move || switch_data(&c2, Some(folder.clone())),
    );
}

/// Moves the data into a sync folder (or back out of one with `None`), then relaunches.
fn switch_data(c: &Rc<Ctx>, folder: Option<PathBuf>) {
    let c = c.clone();
    let working = adw::Toast::new(if folder.is_some() {
        "Copying your notes to the shared folder… Pereplyot restarts when it's done"
    } else {
        "Copying your notes to this computer… Pereplyot restarts when it's done"
    });
    working.set_timeout(0);
    c.toasts.add_toast(working.clone());
    glib::spawn_future_local(async move {
        let done = gio::spawn_blocking(move || {
            fond_read_gtk::fsutil::flush_saves(std::time::Duration::from_secs(60));
            match folder {
                Some(f) => sync_folder::use_folder(&f),
                None => sync_folder::stop(),
            }
        })
        .await
        .unwrap_or_else(|_| Err("it stopped unexpectedly".into()));
        working.dismiss();
        match done {
            Ok(()) => {
                if !relaunch(&c.widgets) {
                    c.toasts.add_toast(adw::Toast::new(
                        "Done. Close and reopen Pereplyot to finish",
                    ));
                    fill(&c);
                }
            }
            Err(e) => {
                let t = adw::Toast::new(&format!("Couldn't do that: {e}"));
                t.set_timeout(0);
                c.toasts.add_toast(t);
            }
        }
    });
}

/// Starts a new Pereplyot a moment after this one quits. False if it couldn't.
fn relaunch(widgets: &Rc<Widgets>) -> bool {
    use std::os::unix::process::CommandExt;
    use std::process::Command;
    let Some(app) = widgets.window.application() else {
        return false;
    };
    let spawned = if std::path::Path::new("/.flatpak-info").exists() {
        Command::new("flatpak-spawn")
            .args(["sh", "-c", "sleep 1; exec pereplyot"])
            .process_group(0)
            .spawn()
    } else {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        Command::new("sh")
            .args(["-c", "sleep 1; exec \"$0\""])
            .arg(exe)
            .process_group(0)
            .spawn()
    };
    if spawned.is_err() {
        return false;
    }
    app.quit();
    true
}

fn start_backups(c: &Rc<Ctx>, dest: PathBuf) {
    if let Err(e) = std::fs::create_dir_all(&dest) {
        c.toasts
            .add_toast(adw::Toast::new(&format!("Couldn't use that folder: {e}")));
        return;
    }
    let mut config = Config::load();
    config.backup_folder = dest.to_string_lossy().into_owned();
    config.save();
    back_up_now(c);
}

fn back_up_now(c: &Rc<Ctx>) {
    let folder = Config::load().backup_folder;
    let c = c.clone();
    fill(&c);
    run_backup(PathBuf::from(folder), false, move |outcome| {
        let message = match outcome {
            Some(Ok(b)) if b.documents == 0 => "Backed up".to_string(),
            Some(Ok(b)) => format!("Backed up, with the notes of {} document(s)", b.documents),
            Some(Err(e)) => e,
            None => "A backup is already running".to_string(),
        };
        c.toasts.add_toast(adw::Toast::new(&message));
        fill(&c);
    });
}

fn restore_newest(c: &Rc<Ctx>) {
    let dest = PathBuf::from(Config::load().backup_folder);
    let c = c.clone();
    glib::spawn_future_local(async move {
        let newest = gio::spawn_blocking(move || backup::list(&dest).into_iter().next())
            .await
            .ok()
            .flatten();
        let Some(newest) = newest else {
            pick_restore(&c);
            return;
        };
        let dialog = adw::MessageDialog::new(
            Some(&c.window),
            Some("Restore from the newest backup?"),
            Some(&format!(
                "The backup made {} brings back notes, notebooks and Library documents missing \
                 here, and highlights a document here lacks. Nothing here is removed or \
                 overwritten, and each document's notes are kept as an earlier version first.",
                ago(newest.created)
            )),
        );
        dialog.add_responses(&[
            ("cancel", "Cancel"),
            ("other", "Choose Another…"),
            ("yes", "Restore"),
        ]);
        dialog.set_response_appearance("yes", adw::ResponseAppearance::Suggested);
        dialog.set_close_response("cancel");
        dialog.connect_response(None, move |_, id| match id {
            "yes" => restore_from(&c.widgets, &c.toasts, newest.path.clone()),
            "other" => pick_restore(&c),
            _ => {}
        });
        dialog.present();
    });
}

fn pick_restore(c: &Rc<Ctx>) {
    let dialog = gtk4::FileDialog::builder()
        .title("Choose a backup (a folder named “Pereplyot backup …”)")
        .build();
    let folder = Config::load().backup_folder;
    if !folder.is_empty() {
        dialog.set_initial_folder(Some(&gio::File::for_path(&folder)));
    }
    let c = c.clone();
    let window = c.window.clone();
    dialog.select_folder(Some(&window), gio::Cancellable::NONE, move |result| {
        let Some(path) = result.ok().and_then(|f| f.path()) else {
            return;
        };
        let c2 = c.clone();
        confirm(
            &c.window,
            "Restore from this backup?",
            "Notes, notebooks and Library documents missing here are brought back, and documents \
             here gain any highlights they lack, including ones deleted since the backup. Nothing \
             here is removed or overwritten, and each document's notes are kept as an earlier \
             version before they change. Documents open in a reader are left alone.",
            "Restore",
            move || restore_from(&c2.widgets, &c2.toasts, path.clone()),
        );
    });
}

fn restore_from(widgets: &Rc<Widgets>, toasts: &adw::ToastOverlay, path: PathBuf) {
    let open: Vec<String> = fond_read_gtk::history::load()
        .into_iter()
        .map(|e| e.hash)
        .chain(
            widgets
                .library
                .borrow()
                .entries()
                .iter()
                .map(|e| e.hash.clone()),
        )
        .filter(|h| fond_read_gtk::existing_reader(h).is_some())
        .collect();
    let (widgets, toasts) = (widgets.clone(), toasts.clone());
    let data = backup::data_dir();
    glib::spawn_future_local(async move {
        let library_file = path.join("library.json");
        let result = gio::spawn_blocking(move || {
            backup::restore(
                &path,
                &data,
                &|h| open.iter().any(|o| o == h),
                fond_read_gtk::versions::now(),
            )
        })
        .await
        .unwrap_or_else(|_| Err("Restore failed unexpectedly".into()));
        let message = match result {
            Ok(r) => {
                let library = crate::library::Library::read(&library_file)
                    .map(|l| widgets.library.borrow_mut().merge_from(&l))
                    .unwrap_or(0);
                crate::ui::window::rebuild_library(&widgets);
                let mut parts = Vec::new();
                for (n, what) in [
                    (r.documents, "documents' notes"),
                    (r.annotations, "highlights"),
                    (r.notebooks, "notebooks"),
                    (library, "Library documents"),
                ] {
                    if n > 0 {
                        parts.push(format!("{n} {what}"));
                    }
                }
                let mut m = if parts.is_empty() {
                    "Nothing was missing; everything in the backup is already here".to_string()
                } else {
                    format!("Brought back {}", parts.join(", "))
                };
                if r.skipped_open > 0 {
                    m.push_str(&format!(
                        "; {} open document(s) left alone — close them and restore again",
                        r.skipped_open
                    ));
                }
                if r.unreadable > 0 {
                    m.push_str(&format!(
                        "; {} file(s) in the backup couldn't be read",
                        r.unreadable
                    ));
                }
                m
            }
            Err(e) => e,
        };
        let t = adw::Toast::new(&message);
        t.set_timeout(0);
        toasts.add_toast(t);
    });
}

pub fn show_versions(widgets: &Rc<Widgets>) {
    let window = dialog_window(&widgets.window, "Earlier versions", 560);
    let toasts = adw::ToastOverlay::new();
    let nav = adw::NavigationView::new();
    toasts.set_child(Some(&nav));
    window.set_content(Some(&toasts));

    let titles = crate::notes_index::known_documents(&widgets.library.borrow());
    let title_of = move |hash: &str| -> String {
        titles
            .get(hash)
            .map(|(t, _, _)| t.clone())
            .unwrap_or_else(|| format!("Unknown document ({})", &hash[..hash.len().min(8)]))
    };

    let page = page_box();
    page.append(&wrapped(
        "Pereplyot keeps a copy of a document's notes when you start changing them, then at most \
         once an hour, and before every bulk change or restore. The last 20 are kept, plus one a \
         day for 90 days.",
    ));
    let docs = notes_versions::documents();
    if docs.is_empty() {
        let empty = wrapped("No earlier versions yet.");
        empty.add_css_class("dim-label");
        page.append(&empty);
    }
    let list = gtk4::ListBox::new();
    list.set_selection_mode(gtk4::SelectionMode::None);
    list.add_css_class("boxed-list");
    for doc in docs {
        let title = title_of(&doc.hash);
        let row = adw::ActionRow::builder()
            .title(glib::markup_escape_text(&title).as_str())
            .subtitle(format!(
                "{} earlier version(s), newest {} · {} note(s) now",
                doc.versions.len(),
                when(doc.versions[0].time),
                notes_versions::current_count(&doc.hash)
            ))
            .activatable(true)
            .build();
        row.add_suffix(&gtk4::Image::from_icon_name("go-next-symbolic"));
        let (nav, toasts) = (nav.clone(), toasts.clone());
        let hash = doc.hash.clone();
        row.connect_activated(move |_| {
            nav.push(&versions_page(&toasts, &hash, &title));
        });
        list.append(&row);
    }
    page.append(&list);
    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_child(Some(&page));
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());
    toolbar.set_content(Some(&scroll));
    nav.add(&adw::NavigationPage::new(&toolbar, "Earlier versions"));
    window.present();
}

fn versions_page(toasts: &adw::ToastOverlay, hash: &str, title: &str) -> adw::NavigationPage {
    let page = page_box();
    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_child(Some(&page));
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());
    toolbar.set_content(Some(&scroll));
    fill_versions(&page, toasts, hash, title);
    adw::NavigationPage::new(&toolbar, title)
}

fn fill_versions(page: &gtk4::Box, toasts: &adw::ToastOverlay, hash: &str, title: &str) {
    while let Some(c) = page.first_child() {
        page.remove(&c);
    }
    let now = notes_versions::current_count(hash);
    page.append(&wrapped(&format!("{now} note(s) now. Restoring a version keeps the current notes as a version too, so it can be undone here.")));
    let list = gtk4::ListBox::new();
    list.set_selection_mode(gtk4::SelectionMode::None);
    list.add_css_class("boxed-list");
    let dir = crate::reader_host::versions_dir(hash);
    for v in fond_read_gtk::versions::list(&dir) {
        let count = notes_versions::count(&v.path);
        let subtitle = match count {
            None => "Can't be read".to_string(),
            Some(n) if n == now => format!("{n} note(s), as many as now"),
            Some(n) if n > now => format!("{n} note(s), {} more than now", n - now),
            Some(n) => format!("{n} note(s), {} fewer than now", now - n),
        };
        let row = adw::ActionRow::builder()
            .title(when(v.time))
            .subtitle(subtitle)
            .build();
        let restore = gtk4::Button::with_label("Restore");
        restore.set_valign(gtk4::Align::Center);
        restore.set_sensitive(count.is_some());
        let (page, toasts, hash, title) = (
            page.clone(),
            toasts.clone(),
            hash.to_string(),
            title.to_string(),
        );
        restore.connect_clicked(move |b| {
            if fond_read_gtk::existing_reader(&hash).is_some() {
                toasts.add_toast(adw::Toast::new("Close the document first, then restore"));
                return;
            }
            let Some(parent) = b.root().and_downcast::<gtk4::Window>() else {
                return;
            };
            let (page, toasts, hash, title, path) =
                (page.clone(), toasts.clone(), hash.clone(), title.clone(), v.path.clone());
            confirm(
                &parent,
                "Restore this version?",
                &format!("The notes for “{title}” go back to how they were then. The current notes are kept as an earlier version."),
                "Restore",
                move || {
                    let message = match notes_versions::restore(&hash, &path) {
                        Ok(()) => "Restored".to_string(),
                        Err(e) => format!("Couldn't restore: {e}"),
                    };
                    toasts.add_toast(adw::Toast::new(&message));
                    fill_versions(&page, &toasts, &hash, &title);
                },
            );
        });
        row.add_suffix(&restore);
        list.append(&row);
    }
    page.append(&list);
}
