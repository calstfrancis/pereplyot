//! Folders a sync client (Nextcloud, Dropbox, Syncthing, …) keeps in step with other computers,
//! found from the clients' own settings so setting up a backup or sync is one click.
//! Kartoteka keeps a copy of this module; change both together.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// What people call it: "Nextcloud", "Dropbox", "Syncthing (Books)".
    pub name: String,
    pub path: PathBuf,
}

const FIXED: &[(&str, &str)] = &[
    ("Nextcloud", "Nextcloud"),
    ("ownCloud", "ownCloud"),
    ("Dropbox", "Dropbox"),
    ("Syncthing", "Sync"),
    ("pCloud", "pCloudDrive"),
    ("MEGA", "MEGA"),
    ("MEGA", "MEGAsync"),
    ("OneDrive", "OneDrive"),
    ("Seafile", "Seafile"),
    ("Google Drive", "Insync"),
    ("Proton Drive", "Proton Drive"),
];

fn expand(home: &Path, raw: &str) -> PathBuf {
    let raw = raw.trim();
    match raw.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None if raw == "~" => home.to_path_buf(),
        None => PathBuf::from(raw),
    }
}

/// `localPath=` lines of a Nextcloud or ownCloud client's settings.
fn qt_client_folders(cfg: &Path, home: &Path) -> Vec<PathBuf> {
    let Ok(text) = fs::read_to_string(cfg) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|l| l.split_once("\\localPath="))
        .map(|(_, p)| expand(home, p.trim_end_matches('/')))
        .collect()
}

fn dropbox_folders(home: &Path) -> Vec<PathBuf> {
    let Ok(text) = fs::read_to_string(home.join(".dropbox/info.json")) else {
        return Vec::new();
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Vec::new();
    };
    ["personal", "business"]
        .iter()
        .filter_map(|k| v.get(k)?.get("path")?.as_str())
        .map(|p| expand(home, p))
        .collect()
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    let end = tag[start..].find('"')? + start;
    Some(
        tag[start..end]
            .replace("&amp;", "&")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&lt;", "<")
            .replace("&gt;", ">"),
    )
}

/// Syncthing's shared folders, with their labels.
fn syncthing_folders(home: &Path) -> Vec<(String, PathBuf)> {
    let candidates = [
        home.join(".local/state/syncthing/config.xml"),
        home.join(".config/syncthing/config.xml"),
    ];
    let Some(text) = candidates.iter().find_map(|p| fs::read_to_string(p).ok()) else {
        return Vec::new();
    };
    text.split("<folder ")
        .skip(1)
        .filter_map(|rest| {
            let tag = &rest[..rest.find('>')?];
            let path = expand(home, &attr(tag, "path")?);
            let label = attr(tag, "label").filter(|l| !l.is_empty());
            Some((label.unwrap_or_else(|| "Syncthing".into()), path))
        })
        .collect()
}

/// Every sync-client folder that exists under this `home`, most specific source first.
pub fn detect_in(home: &Path) -> Vec<Place> {
    let mut found: Vec<Place> = Vec::new();
    let mut add = |name: String, path: PathBuf| {
        if path.is_dir() && !found.iter().any(|p| p.path == path) && path != home {
            found.push(Place { name, path });
        }
    };
    for cfg in [
        home.join(".config/Nextcloud/nextcloud.cfg"),
        home.join(".var/app/com.nextcloud.desktopclient.nextcloud/config/Nextcloud/nextcloud.cfg"),
    ] {
        for p in qt_client_folders(&cfg, home) {
            add("Nextcloud".into(), p);
        }
    }
    for p in qt_client_folders(&home.join(".config/ownCloud/owncloud.cfg"), home) {
        add("ownCloud".into(), p);
    }
    for p in dropbox_folders(home) {
        add("Dropbox".into(), p);
    }
    for (label, p) in syncthing_folders(home) {
        let name = if label == "Syncthing" {
            label
        } else {
            format!("Syncthing ({label})")
        };
        add(name, p);
    }
    for (name, dir) in FIXED {
        add((*name).into(), home.join(dir));
    }
    let names: Vec<String> = found.iter().map(|p| p.name.clone()).collect();
    for place in &mut found {
        if names.iter().filter(|n| **n == place.name).count() > 1 {
            if let Some(dir) = place.path.file_name() {
                place.name = format!("{} ({})", place.name, dir.to_string_lossy());
            }
        }
    }
    found
}

pub fn detect() -> Vec<Place> {
    detect_in(&glib::home_dir())
}

/// The sync-client folder `path` lies in, if any; the deepest one wins.
pub fn place_of<'a>(path: &Path, places: &'a [Place]) -> Option<&'a Place> {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    places
        .iter()
        .filter(|p| {
            let base = fs::canonicalize(&p.path).unwrap_or_else(|_| p.path.clone());
            path.starts_with(&p.path) || real.starts_with(&base)
        })
        .max_by_key(|p| p.path.components().count())
}

/// "Nextcloud" for a folder inside one, else the path with the home folder shown as `~`.
pub fn describe(path: &Path, places: &[Place]) -> String {
    if let Some(place) = place_of(path, places) {
        return place.name.clone();
    }
    let home = glib::home_dir();
    match path.strip_prefix(&home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".into(),
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => path.display().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sync-places-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn client_settings_are_read_and_only_existing_folders_offered() {
        let h = home("clients");
        fs::create_dir_all(h.join(".config/Nextcloud")).unwrap();
        fs::create_dir_all(h.join("Cloud/Work")).unwrap();
        fs::write(
            h.join(".config/Nextcloud/nextcloud.cfg"),
            format!(
                "[Accounts]\n0\\Folders\\1\\localPath={}/Cloud/Work/\n0\\Folders\\2\\localPath={}/Gone/\n",
                h.display(),
                h.display()
            ),
        )
        .unwrap();
        fs::create_dir_all(h.join(".dropbox")).unwrap();
        fs::create_dir_all(h.join("Box")).unwrap();
        fs::write(
            h.join(".dropbox/info.json"),
            format!(r#"{{"personal":{{"path":"{}/Box"}}}}"#, h.display()),
        )
        .unwrap();
        fs::create_dir_all(h.join(".local/state/syncthing")).unwrap();
        fs::create_dir_all(h.join("Books")).unwrap();
        fs::write(
            h.join(".local/state/syncthing/config.xml"),
            r#"<configuration><folder id="a" label="Books &amp; notes" path="~/Books" type="sendreceive"></folder></configuration>"#,
        )
        .unwrap();
        fs::create_dir_all(h.join("pCloudDrive")).unwrap();

        let found = detect_in(&h);
        let names: Vec<&str> = found.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Nextcloud",
                "Dropbox",
                "Syncthing (Books & notes)",
                "pCloud"
            ]
        );
        assert_eq!(found[0].path, h.join("Cloud/Work"));
        assert_eq!(found[2].path, h.join("Books"));
        let _ = fs::remove_dir_all(&h);
    }

    #[test]
    fn two_of_a_kind_are_told_apart_and_the_deepest_place_wins() {
        let h = home("twins");
        fs::create_dir_all(h.join("Nextcloud")).unwrap();
        fs::create_dir_all(h.join("Other")).unwrap();
        fs::create_dir_all(h.join(".config/Nextcloud")).unwrap();
        fs::write(
            h.join(".config/Nextcloud/nextcloud.cfg"),
            format!("0\\Folders\\1\\localPath={}/Other\n", h.display()),
        )
        .unwrap();
        let found = detect_in(&h);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].name, "Nextcloud (Other)");
        assert_eq!(found[1].name, "Nextcloud (Nextcloud)");
        let inner = h.join("Nextcloud/Pereplyot backups");
        assert_eq!(place_of(&inner, &found).unwrap().path, h.join("Nextcloud"));
        assert!(place_of(&h.join("Elsewhere"), &found).is_none());
        let _ = fs::remove_dir_all(&h);
    }
}
