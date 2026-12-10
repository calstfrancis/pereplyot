use std::cell::Cell;
use std::path::Path;

use gtk4::{gio, glib, prelude::*};

const APP_ID: &str = "io.github.calstfrancis.Kartoteka";

thread_local! {
    static INSTALLED: Cell<Option<bool>> = const { Cell::new(None) };
}

/// Whether Kartoteka can be reached, as of the last [`probe`]; `None` until one has answered.
pub fn installed() -> Option<bool> {
    INSTALLED.with(Cell::get)
}

/// Asks, without blocking, whether Kartoteka is running or can be started on the
/// session bus, or failing that is on the PATH, and keeps the answer for [`installed`].
pub fn probe() {
    glib::spawn_future_local(async {
        let found = on_bus().await.unwrap_or(false)
            || glib::find_program_in_path("kartoteka-gtk").is_some();
        INSTALLED.with(|c| c.set(Some(found)));
    });
}

async fn on_bus() -> Result<bool, glib::Error> {
    let connection = gio::bus_get_future(gio::BusType::Session).await?;
    for method in ["ListNames", "ListActivatableNames"] {
        let reply = connection
            .call_future(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                "org.freedesktop.DBus",
                method,
                None,
                Some(glib::VariantTy::new("(as)").expect("valid type")),
                gio::DBusCallFlags::NONE,
                5_000,
            )
            .await?;
        if let Some((names,)) = reply.get::<(Vec<String>,)>() {
            if names.iter().any(|n| n == APP_ID) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

pub fn hand_off(path: &Path) {
    let file = path.to_path_buf();
    glib::spawn_future_local(async move {
        let note = match open_over_dbus(&file).await {
            Ok(()) => "Sent to Kartoteka — finish adding it there".to_string(),
            Err(_) => match std::process::Command::new("kartoteka-gtk")
                .arg(&file)
                .spawn()
            {
                Ok(_) => "Opening Kartoteka — finish adding the file there".to_string(),
                Err(_) => "Kartoteka is not installed here".to_string(),
            },
        };
        fond_read_gtk::reader_host::toast_in_readers(&note);
    });
}

async fn open_over_dbus(file: &Path) -> Result<(), glib::Error> {
    let connection = gio::bus_get_future(gio::BusType::Session).await?;
    let uri = gio::File::for_path(file).uri().to_string();
    let args = (
        vec![uri],
        std::collections::HashMap::<String, glib::Variant>::new(),
    );
    connection
        .call_future(
            Some(APP_ID),
            "/io/github/calstfrancis/Kartoteka",
            "org.freedesktop.Application",
            "Open",
            Some(&args.to_variant()),
            None,
            gio::DBusCallFlags::NONE,
            30_000,
        )
        .await?;
    Ok(())
}
