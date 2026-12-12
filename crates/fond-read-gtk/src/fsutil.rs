use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(suffix);
    path.with_file_name(name)
}

/// Write via a temp file in the same directory, fsync, then rename over `path`, keeping the
/// previous contents as `<name>.bak`. A crash or full disk leaves either the old or the new file.
pub fn write_atomic(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let tmp = sibling(
        path,
        &format!(
            ".tmp-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ),
    );
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(contents)?;
        f.sync_all()?;
    }
    if path.exists() {
        let _ = fs::copy(path, sibling(path, ".bak"));
    }
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })?;
    // Make the rename itself survive a power cut.
    if let Some(dir) = path.parent() {
        if let Ok(d) = fs::File::open(dir) {
            let _ = d.sync_all();
        }
    }
    Ok(())
}

/// Parse a settings file one field at a time: a field of the wrong type (or a value out of
/// range for it) is left at its default instead of discarding every other setting. `None` only
/// when the text is not a JSON object at all.
pub fn lenient<T>(text: &str) -> Option<T>
where
    T: serde::de::DeserializeOwned + serde::Serialize + Default,
{
    let given: serde_json::Value = serde_json::from_str(text).ok()?;
    let given = given.as_object()?;
    let mut merged = serde_json::to_value(T::default()).ok()?;
    for (key, value) in given {
        let mut trial = merged.clone();
        if let Some(object) = trial.as_object_mut() {
            object.insert(key.clone(), value.clone());
        }
        if serde_json::from_value::<T>(trial.clone()).is_ok() {
            merged = trial;
        }
    }
    serde_json::from_value(merged).ok()
}

/// What reading a persisted file found.
pub enum Loaded<T> {
    Missing,
    Ok(T),
    /// The file existed but didn't parse, and has been moved aside to `quarantined`; or it
    /// couldn't be read at all, and has been left where it is (`quarantined` is `None`).
    Corrupt {
        quarantined: Option<PathBuf>,
        recovered_from_backup: Option<T>,
    },
}

/// Rename a file that won't parse to `<name>.corrupt-<unix time>`, out of the way of the next
/// save.
pub fn set_aside(path: &Path) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Never over an earlier set-aside copy from the same second.
    let quarantined = (0..)
        .map(|n| match n {
            0 => sibling(path, &format!(".corrupt-{stamp}")),
            n => sibling(path, &format!(".corrupt-{stamp}-{n}")),
        })
        .find(|p| fs::symlink_metadata(p).is_err())
        .expect("an unused name");
    let _ = fs::rename(path, &quarantined);
    quarantined
}

/// Read and parse `path`. A file that fails to parse is renamed to `<name>.corrupt-<unix time>`
/// instead of being left to be overwritten by the next save, and `<name>.bak` is tried as a
/// fallback.
pub fn load_checked<T>(path: &Path, parse: impl Fn(&str) -> Option<T>) -> Loaded<T> {
    // A read that fails for a reason other than the file not being there (a sync client holding
    // it, a network drive hiccup) is tried again before the file is judged unreadable.
    let mut attempt = 0;
    let text = loop {
        match fs::read_to_string(path) {
            Ok(t) => break Some(t),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Loaded::Missing,
            Err(e) if e.kind() == std::io::ErrorKind::InvalidData => break Some(String::new()),
            Err(_) if attempt < 3 => {
                attempt += 1;
                std::thread::sleep(std::time::Duration::from_millis(60));
            }
            Err(_) => break None,
        }
    };
    let backup = || {
        fs::read_to_string(sibling(path, ".bak"))
            .ok()
            .and_then(|t| parse(&t).map(|v| (t, v)))
    };
    let Some(text) = text else {
        // Unreadable is not damaged: leave the file alone for the next try.
        return Loaded::Corrupt {
            quarantined: None,
            recovered_from_backup: backup().map(|(_, v)| v),
        };
    };
    if let Some(v) = parse(&text) {
        return Loaded::Ok(v);
    }
    let quarantined = set_aside(path);
    let recovered_from_backup = backup().map(|(t, v)| {
        // Put the recovered copy back in place, or the next load would find nothing and the
        // next save but one would rotate the good backup away.
        let _ = write_atomic(path, t.as_bytes());
        v
    });
    Loaded::Corrupt {
        quarantined: Some(quarantined),
        recovered_from_backup,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("pereplyot-fsutil-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn parse_num(s: &str) -> Option<u32> {
        s.trim().parse().ok()
    }

    #[test]
    fn atomic_write_keeps_backup_and_leaves_no_tmp() {
        let d = dir("atomic");
        let p = d.join("a.json");
        write_atomic(&p, b"1").unwrap();
        write_atomic(&p, b"2").unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), "2");
        assert_eq!(fs::read_to_string(sibling(&p, ".bak")).unwrap(), "1");
        let leftovers = fs::read_dir(&d)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
            .count();
        assert_eq!(leftovers, 0);
    }

    #[test]
    fn missing_file_is_missing() {
        let d = dir("missing");
        assert!(matches!(
            load_checked(&d.join("nope"), parse_num),
            Loaded::Missing
        ));
    }

    #[test]
    fn corrupt_file_is_quarantined_and_backup_used() {
        let d = dir("corrupt");
        let p = d.join("a.json");
        write_atomic(&p, b"7").unwrap();
        write_atomic(&p, b"8").unwrap();
        fs::write(&p, b"{truncated").unwrap();
        match load_checked(&p, parse_num) {
            Loaded::Corrupt {
                quarantined,
                recovered_from_backup,
            } => {
                assert!(quarantined.unwrap().exists());
                assert_eq!(recovered_from_backup, Some(7));
            }
            _ => panic!("expected corrupt"),
        }
        // The recovered copy is back in place, so the next load still finds it.
        assert!(matches!(load_checked(&p, parse_num), Loaded::Ok(7)));
        write_atomic(&p, b"9").unwrap();
        write_atomic(&p, b"10").unwrap();
        assert!(matches!(load_checked(&p, parse_num), Loaded::Ok(10)));
    }

    #[test]
    fn unreadable_file_is_left_in_place() {
        let d = dir("unreadable");
        let p = d.join("a.json");
        write_atomic(&p, b"5").unwrap();
        fs::rename(&p, sibling(&p, ".bak")).unwrap();
        fs::create_dir(&p).unwrap();
        match load_checked(&p, parse_num) {
            Loaded::Corrupt {
                quarantined: None,
                recovered_from_backup,
            } => assert_eq!(recovered_from_backup, Some(5)),
            _ => panic!("expected unreadable"),
        }
        assert!(p.is_dir());
    }

    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq)]
    #[serde(default)]
    struct Settings {
        theme: String,
        size: u32,
        names: Vec<String>,
    }

    #[test]
    fn a_wrong_field_costs_only_that_field() {
        let got: Settings =
            lenient(r#"{"theme":"dark","size":"huge","names":["a"],"future":1}"#).unwrap();
        assert_eq!(
            got,
            Settings {
                theme: "dark".into(),
                size: 0,
                names: vec!["a".into()]
            }
        );
        assert!(lenient::<Settings>("[1,2]").is_none());
        assert!(lenient::<Settings>("{broken").is_none());
    }
}
