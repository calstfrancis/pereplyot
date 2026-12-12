//! Other people's notes on a document (`layers/<hash>/<name>.json`), kept apart from your own sidecar.

use std::path::PathBuf;

use fond_read_gtk::fsutil;
use fond_read_gtk::layer::LayerFile;

fn dir(hash: &str) -> PathBuf {
    crate::paths::data_dir().join("layers").join(hash)
}

pub fn load(hash: &str) -> Vec<LayerFile> {
    let Ok(entries) = std::fs::read_dir(dir(hash)) else {
        return Vec::new();
    };
    let mut out: Vec<LayerFile> = entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| LayerFile::parse(&std::fs::read_to_string(e.path()).ok()?).ok())
        .collect();
    out.sort_by_key(|l| l.name.to_lowercase());
    out
}

pub fn save(hash: &str, layer: &LayerFile) -> Result<(), String> {
    let json = layer.to_json()?;
    fsutil::write_atomic(&path_for(hash, layer), json.as_bytes()).map_err(|e| e.to_string())
}

fn name_in(path: &std::path::Path) -> Option<String> {
    Some(
        LayerFile::parse(&std::fs::read_to_string(path).ok()?)
            .ok()?
            .name,
    )
}

/// The layer's own file: its simplified name, numbered when another layer's name simplifies to
/// the same thing ("Ann's notes" and "Ann s notes"), so neither replaces the other.
fn path_for(hash: &str, layer: &LayerFile) -> PathBuf {
    let stem = layer.stem();
    (1..)
        .map(|n| match n {
            1 => dir(hash).join(format!("{stem}.json")),
            n => dir(hash).join(format!("{stem}-{n}.json")),
        })
        .find(|p| !p.exists() || name_in(p).map_or(true, |other| other == layer.name))
        .expect("an unused name")
}

pub fn remove(hash: &str, name: &str) {
    let Ok(entries) = std::fs::read_dir(dir(hash)) else {
        return;
    };
    for path in entries.flatten().map(|e| e.path()) {
        if path.extension().is_some_and(|x| x == "json") && name_in(&path).as_deref() == Some(name)
        {
            let _ = std::fs::remove_file(&path);
        }
    }
}
