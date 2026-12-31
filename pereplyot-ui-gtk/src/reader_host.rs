//! The plain-file [`fond_read_gtk::ReaderHost`] implementation: no vault, no library, no
//! note frontmatter — every document is identified only by its content hash, matching the
//! hash `fond-read-gtk`'s own open-reader dedup registry already keys on. Two files per
//! document under `~/.local/share/pereplyot/`:
//!
//! - `annotations/<hash>.json` — the [`fond_annot::AnnotationSidecar`], byte-compatible with
//!   what Kartoteka/Sputnik write, so a sidecar is portable between all three as long as
//!   the file's blob hash matches.
//! - `meta/<hash>.json` — `{ progress, page_label_override, bookmarks }`, the fields
//!   Kartoteka keeps on a note's frontmatter instead — a bare local file has no note to
//!   piggyback on.

use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use fond_read_gtk::fsutil;
use fond_read_gtk::store::SidecarSync;
use fond_read_gtk::ReaderHost;
use serde::{Deserialize, Serialize};

use crate::ui::{toast, Widgets};

fn data_dir() -> PathBuf {
    glib::user_data_dir().join("pereplyot")
}

/// Earlier versions of a document's notes, for "Earlier versions…".
pub fn versions_dir(hash: &str) -> PathBuf {
    data_dir().join("versions").join(hash)
}

pub fn annotations_path(hash: &str) -> PathBuf {
    data_dir().join("annotations").join(format!("{hash}.json"))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct LocalMeta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    progress: Option<fond_annot::Progress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    page_label_override: Option<fond_annot::PageLabelOverride>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    bookmarks: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    citation_key: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    reading_mode: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    paginated: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    position: Option<(u32, f32)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pins: Vec<(u32, [f32; 4], i32, i32)>,
    #[serde(default, skip_serializing_if = "is_false")]
    import_offered: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

impl LocalMeta {
    fn path(hash: &str) -> PathBuf {
        data_dir().join("meta").join(format!("{hash}.json"))
    }

    fn load(hash: &str) -> LocalMeta {
        match fsutil::load_checked(&Self::path(hash), |t| serde_json::from_str(t).ok()) {
            fsutil::Loaded::Ok(meta) => meta,
            fsutil::Loaded::Missing => LocalMeta::default(),
            fsutil::Loaded::Corrupt {
                recovered_from_backup,
                ..
            } => recovered_from_backup.unwrap_or_default(),
        }
    }

    fn save(&self, hash: &str) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            fsutil::save_reporting(
                &Self::path(hash),
                json.as_bytes(),
                "your bookmarks and pins",
            );
        }
    }
}

fn merged_notice(n: usize) -> String {
    format!("Kept {n} change(s) to these notes made in another window or app")
}

fn toast_anywhere(widgets: &Rc<Widgets>, message: &str) {
    if !fond_read_gtk::reader_host::toast_in_readers(message) {
        toast(widgets, message);
    }
}

fn toast_action_anywhere(widgets: &Rc<Widgets>, message: &str, label: &str, action: Rc<dyn Fn()>) {
    if fond_read_gtk::reader_host::toast_in_readers_with(message, Some((label, action.clone()))) {
        return;
    }
    let toast = libadwaita::Toast::new(message);
    toast.set_button_label(Some(label));
    toast.connect_button_clicked(move |_| action());
    widgets.toasts.add_toast(toast);
}

pub struct LocalReaderHost {
    widgets: Rc<Widgets>,
    hash: String,
    sync: SidecarSync,
}

impl LocalReaderHost {
    pub fn for_document(widgets: &Rc<Widgets>, hash: &str) -> Rc<dyn ReaderHost> {
        Rc::new(LocalReaderHost {
            widgets: widgets.clone(),
            hash: hash.to_string(),
            sync: SidecarSync::with_versions(versions_dir(hash)),
        })
    }

    fn annotations_path(&self) -> PathBuf {
        data_dir()
            .join("annotations")
            .join(format!("{}.json", self.hash))
    }
}

impl ReaderHost for LocalReaderHost {
    fn load_annotations(&self) -> fond_annot::AnnotationSidecar {
        let report = self.sync.load(&self.annotations_path(), || {
            fond_annot::AnnotationSidecar::new(&self.hash)
        });
        if let Some(w) = report.warning {
            self.notify(&w);
        }
        report.sidecar
    }

    fn save_annotations(
        &self,
        sidecar: &fond_annot::AnnotationSidecar,
    ) -> Result<Option<fond_annot::AnnotationSidecar>, String> {
        let saved = self.sync.save(&self.annotations_path(), sidecar)?;
        if saved.outside > 0 {
            self.notify(&merged_notice(saved.outside));
        }
        queue_markdown(&self.hash, saved.merged.as_ref().unwrap_or(sidecar));
        crate::porog_status::context(
            &self.hash,
            crate::porog_status::newest_highlight(saved.merged.as_ref().unwrap_or(sidecar)),
        );
        Ok(saved.merged)
    }

    fn save_progress(&self, progress: fond_annot::Progress) {
        crate::porog_status::progress(&self.hash, progress);
        let mut meta = LocalMeta::load(&self.hash);
        meta.progress = Some(progress);
        meta.save(&self.hash);
    }

    fn page_label_override(&self) -> Option<fond_annot::PageLabelOverride> {
        LocalMeta::load(&self.hash).page_label_override
    }

    fn set_page_label_override(&self, value: Option<fond_annot::PageLabelOverride>) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.page_label_override = value;
        meta.save(&self.hash);
    }

    fn notify(&self, message: &str) {
        toast_anywhere(&self.widgets, message);
    }

    fn notify_action(&self, message: &str, label: &str, action: Rc<dyn Fn()>) {
        toast_action_anywhere(&self.widgets, message, label, action);
    }

    fn open_document(&self, path: &std::path::Path) {
        crate::ui::window::open_path(&self.widgets, path.to_path_buf());
    }

    fn load_bookmarks(&self) -> Vec<u32> {
        LocalMeta::load(&self.hash).bookmarks
    }

    fn save_bookmarks(&self, pages: &[u32]) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.bookmarks = pages.to_vec();
        meta.save(&self.hash);
    }

    fn reading_mode(&self) -> bool {
        LocalMeta::load(&self.hash).reading_mode
    }

    fn set_reading_mode(&self, on: bool) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.reading_mode = on;
        meta.save(&self.hash);
    }

    fn epub_paginated(&self) -> bool {
        LocalMeta::load(&self.hash).paginated
    }

    fn set_epub_paginated(&self, on: bool) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.paginated = on;
        meta.save(&self.hash);
    }

    fn position(&self) -> Option<(u32, f32)> {
        LocalMeta::load(&self.hash).position
    }

    fn save_position(&self, page: u32, fraction: f32) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.position = Some((page, fraction));
        meta.save(&self.hash);
    }

    fn pins(&self) -> Vec<(u32, [f32; 4], i32, i32)> {
        LocalMeta::load(&self.hash).pins
    }

    fn library_action(&self) -> Option<Rc<dyn Fn()>> {
        if self.widgets.library.borrow().contains(&self.hash) {
            return None;
        }
        let entry = fond_read_gtk::history::load()
            .into_iter()
            .find(|e| e.hash == self.hash)?;
        let widgets = self.widgets.clone();
        Some(Rc::new(move || {
            crate::ui::window::add_to_library(&widgets, &entry)
        }))
    }

    fn citation(&self) -> Option<fond_read_gtk::Citation> {
        let path = fond_read_gtk::history::load()
            .into_iter()
            .find(|e| e.hash == self.hash)
            .map(|e| e.path);
        let library = if cited_elsewhere(&self.hash) {
            fond_read_gtk::LibraryState::Unknown
        } else {
            let installed = crate::kartoteka::installed();
            crate::kartoteka::probe();
            match (installed, path.clone()) {
                (Some(false), _) => fond_read_gtk::LibraryState::Missing("Kartoteka"),
                (_, Some(path)) => fond_read_gtk::LibraryState::Add(
                    "Kartoteka",
                    Rc::new(move || crate::kartoteka::hand_off(&path)),
                ),
                (_, None) => fond_read_gtk::LibraryState::Unknown,
            }
        };
        Some(local_citation(&self.hash, path, library))
    }

    fn import_offered(&self) -> bool {
        LocalMeta::load(&self.hash).import_offered
    }

    fn set_import_offered(&self) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.import_offered = true;
        meta.save(&self.hash);
    }

    fn save_pins(&self, pins: &[(u32, [f32; 4], i32, i32)]) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.pins = pins.to_vec();
        meta.save(&self.hash);
    }

    fn citation_key(&self) -> Option<String> {
        citation_key_of(&self.hash)
    }

    fn set_citation_key(&self, key: Option<String>) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.citation_key = key.clone();
        meta.save(&self.hash);
        if let Some(mut record) = crate::bib_store::load(&self.hash) {
            record.key = key.unwrap_or_default();
            crate::bib_store::save(&self.hash, &record);
        }
    }

    fn cite_text(&self, form: fond_read_gtk::CiteForm, locator: &str) -> Option<String> {
        let record = crate::bib_store::load(&self.hash).filter(|r| !r.title.is_empty())?;
        let style = crate::config::Config::load().citation_style;
        match form {
            fond_read_gtk::CiteForm::Footnote => {
                crate::cite::footnote(&record, &style, Some(locator).filter(|l| !l.is_empty())).ok()
            }
            fond_read_gtk::CiteForm::Reference => crate::cite::reference(&record, &style).ok(),
        }
    }

    fn bibliography_yaml(&self, hashes: &[String]) -> Option<String> {
        crate::bib_store::yaml_for(hashes)
    }

    fn lookup_templates(&self) -> Vec<(String, String)> {
        crate::config::Config::load().lookup_templates
    }

    fn layers(&self) -> Vec<fond_read_gtk::layer::LayerFile> {
        crate::layers_store::load(&self.hash)
    }

    fn add_layer(&self, layer: &fond_read_gtk::layer::LayerFile) -> Result<(), String> {
        crate::layers_store::save(&self.hash, layer)
    }

    fn remove_layer(&self, name: &str) {
        crate::layers_store::remove(&self.hash, name);
    }

    fn person_name(&self) -> String {
        let real = glib::real_name().to_string_lossy().into_owned();
        if real.trim().is_empty() || real == "Unknown" {
            glib::user_name().to_string_lossy().into_owned()
        } else {
            real
        }
    }

    fn find_owned(
        &self,
        entry: &pereplyot_core::refs::ParsedRef,
    ) -> Option<fond_read_gtk::OwnedCopy> {
        crate::bib_store::find_owned(entry, &self.hash)
            .map(|(hash, title)| fond_read_gtk::OwnedCopy { hash, title })
    }

    fn open_owned(&self, copy: &fond_read_gtk::OwnedCopy, locator: Option<&str>) {
        crate::ui::window::open_cited(&self.widgets, &copy.hash, locator);
    }

    fn details_action(&self) -> Option<fond_read_gtk::WindowAction> {
        let (hash, widgets) = (self.hash.clone(), self.widgets.clone());
        Some(Rc::new(move |parent| {
            crate::ui::details::show(parent, &hash, &widgets)
        }))
    }
}

/// "Author and Writer · 2019": the first two family names (or the first and "et al."), then the year.
fn byline(record: &pereplyot_core::record::Record) -> String {
    let people = if record.authors.is_empty() {
        &record.editors
    } else {
        &record.authors
    };
    let families: Vec<String> = people
        .iter()
        .map(|n| pereplyot_core::record::family_of(n))
        .collect();
    let names = match families.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        [a, ..] => format!("{a} et al."),
    };
    match record.year {
        Some(y) if names.is_empty() => y.to_string(),
        Some(y) => format!("{names} · {y}"),
        None => names,
    }
}

/// What the Cite button shows for a document Pereplyot keeps the record of itself.
fn local_citation(
    hash: &str,
    path: Option<PathBuf>,
    library: fond_read_gtk::LibraryState,
) -> fond_read_gtk::Citation {
    let key = citation_key_of(hash);
    let record = crate::bib_store::load(hash)
        .filter(|r| !r.title.trim().is_empty())
        .map(|mut r| {
            if r.key.is_empty() {
                r.key = key
                    .clone()
                    .unwrap_or_else(|| crate::bib_store::generate_key(&r, hash));
            }
            r
        });
    let save_as = match (&record, path.as_ref().and_then(|p| p.parent())) {
        (Some(r), Some(folder)) => Some((folder.to_path_buf(), r.key.clone())),
        _ => None,
    };
    fond_read_gtk::Citation {
        summary: record.as_ref().map(|r| (r.title.clone(), byline(r))),
        key,
        library,
        bibtex: record.as_ref().map(|r| r.to_bibtex()),
        ris: record.as_ref().map(|r| r.to_ris()),
        save_as,
    }
}

/// A key set by hand (in Export notes…) means the document already lives in a reference manager,
/// so it isn't offered to Kartoteka again.
pub fn cited_elsewhere(hash: &str) -> bool {
    LocalMeta::load(hash).citation_key.is_some()
}

/// How many annotations are stored locally for a content hash.
/// The bibliography key a document is cited by, wherever Pereplyot keeps its own record of it.
/// Read what opening `hash` from `path` will ask for, so that the GTK thread then finds it in
/// memory instead of waiting on a slow or network data folder. Call off the GTK thread.
pub fn prefetch(hash: &str, path: &Path) {
    let _ = LocalMeta::load(hash);
    let _ = citation_key_of(hash);
    let _ = fsutil::read_cached(&annotations_path(hash));
    for earlier in crate::paths::earlier_hashes(path, hash) {
        let _ = local_annotation_count(&earlier);
    }
}

/// Whether reading progress is already in memory, as `(hash, progress)` pairs, for each of
/// `hashes`. Call off the GTK thread.
pub fn saved_progress_of(hashes: &[String]) -> Vec<(String, Option<fond_annot::Progress>)> {
    hashes
        .iter()
        .map(|h| (h.clone(), saved_progress(h)))
        .collect()
}

pub fn citation_key_of(hash: &str) -> Option<String> {
    crate::bib_store::load(hash)
        .map(|r| r.key)
        .filter(|k| !k.is_empty())
        .or_else(|| LocalMeta::load(hash).citation_key)
}

pub fn local_annotation_count(hash: &str) -> usize {
    let path = data_dir().join("annotations").join(format!("{hash}.json"));
    fsutil::read_cached(&path)
        .ok()
        .and_then(|t| fond_annot::AnnotationSidecar::parse(&t, &path).ok())
        .map_or(0, |s| s.annotations.len())
}

/// Carry the notes, bookmarks and reading position stored for `old_hash` over to `new_hash`
/// (the same file after it was re-saved or OCR'd). The old copies are left in place.
pub fn reattach_local(old_hash: &str, new_hash: &str) -> Result<(), String> {
    let old = data_dir()
        .join("annotations")
        .join(format!("{old_hash}.json"));
    let text = fs::read_to_string(&old).map_err(|e| e.to_string())?;
    let mut sidecar =
        fond_annot::AnnotationSidecar::parse(&text, &old).map_err(|e| e.to_string())?;
    sidecar.key = new_hash.to_string();
    if sidecar.pdf_hash.is_some() {
        sidecar.pdf_hash = Some(new_hash.to_string());
    }
    let json = sidecar.to_json().map_err(|e| e.to_string())?;
    let new = data_dir()
        .join("annotations")
        .join(format!("{new_hash}.json"));
    fsutil::write_atomic(&new, json.as_bytes()).map_err(|e| e.to_string())?;
    let old_meta = LocalMeta::load(old_hash);
    if old_meta.progress.is_some() || !old_meta.bookmarks.is_empty() {
        let mut meta = LocalMeta::load(new_hash);
        meta.progress = meta.progress.or(old_meta.progress);
        if meta.bookmarks.is_empty() {
            meta.bookmarks = old_meta.bookmarks;
        }
        meta.page_label_override = meta.page_label_override.or(old_meta.page_label_override);
        meta.citation_key = meta.citation_key.or(old_meta.citation_key);
        meta.save(new_hash);
    }
    Ok(())
}

/// The notes stored for `hash`, if any.
fn local_sidecar(hash: &str) -> Option<fond_annot::AnnotationSidecar> {
    let path = data_dir().join("annotations").join(format!("{hash}.json"));
    let text = fs::read_to_string(&path).ok()?;
    fond_annot::AnnotationSidecar::parse(&text, &path).ok()
}

/// Brings the notes made on another version of a PDF onto `new_path`: each is found again by its
/// words, and the ones that could not be placed with certainty are marked as such, never dropped.
/// Blocking. Bookmarks and the reading position are not carried, since their pages no longer mean
/// the same thing.
pub fn reattach_reanchored(
    old_hash: &str,
    new_hash: &str,
    new_path: &std::path::Path,
) -> Result<fond_read_gtk::carry::Summary, String> {
    let old = local_sidecar(old_hash).ok_or("the earlier version's notes can't be read")?;
    let old_pages = old
        .annotations
        .iter()
        .filter_map(|a| a.page)
        .max()
        .unwrap_or(1);
    let (sidecar, summary) = fond_read_gtk::carry::carry(&old, old_pages, new_path, new_hash)
        .ok_or("the new file couldn't be read")?;
    let json = sidecar.to_json().map_err(|e| e.to_string())?;
    let target = data_dir()
        .join("annotations")
        .join(format!("{new_hash}.json"));
    fsutil::write_atomic(&target, json.as_bytes()).map_err(|e| e.to_string())?;
    Ok(summary)
}

/// The saved progress/page for a document, if any — used to pick `show_pdf_reader`'s
/// `start_page` and `show_epub_reader`'s `start_progress` before the reader (and thus its
/// own `LocalReaderHost`) has been constructed.
pub fn saved_progress(hash: &str) -> Option<fond_annot::Progress> {
    LocalMeta::load(hash).progress
}

/// The page numbers the reader set for this document, if they set any.
pub fn saved_page_numbers(hash: &str) -> Option<fond_annot::PageLabelOverride> {
    LocalMeta::load(hash).page_label_override
}

/// How to route a document's annotations/progress when Pereplyot was launched on another
/// app's behalf (Kartoteka, or Sputnik) instead of standalone — see `main.rs`'s CLI parsing
/// and `README.md`'s "Relationship to Kartoteka and Sputnik" section for the full story.
/// `None` (the default, plain `pereplyot <file>` invocation) means the usual
/// [`LocalReaderHost`], unchanged.
pub enum HostOverride {
    /// Kartoteka, or a Sputnik "library reading" — both resolve to the exact same
    /// `notes/<key>.md` + `annots/<key>.json` a `fond_bib::Library` opened on `root`
    /// already reads/writes today; `hash` is still needed for the (vault-unaware)
    /// bookmarks feature, which stays local regardless of override.
    Vault {
        root: PathBuf,
        key: String,
        hash: String,
    },
    /// A Sputnik course material — not vault-linked, so there's no `key`; the caller
    /// already knows the exact file each field belongs at (Sputnik's own
    /// `annots/<hash>.json` / `material-progress/<hash>.json`) and hands the paths
    /// straight over. `progress` is optional since a caller that doesn't track resume
    /// position at all can simply omit it.
    ExternalPaths {
        annotations: PathBuf,
        progress: Option<PathBuf>,
        hash: String,
    },
}

impl HostOverride {
    pub fn hash(&self) -> &str {
        match self {
            HostOverride::Vault { hash, .. } | HostOverride::ExternalPaths { hash, .. } => hash,
        }
    }
}

/// Build the right `ReaderHost` for this open — the plain local one for an ordinary
/// standalone open, or one of the two override variants when Pereplyot was launched on
/// another app's behalf. The only place that decides which storage a document's
/// annotations land in.
pub fn build_host(
    widgets: &Rc<Widgets>,
    hash: &str,
    override_: Option<HostOverride>,
) -> Result<Rc<dyn ReaderHost>, String> {
    match override_ {
        None => Ok(LocalReaderHost::for_document(widgets, hash)),
        Some(HostOverride::Vault { root, key, hash }) => {
            VaultReaderHost::build(widgets, root, key, hash)
        }
        Some(HostOverride::ExternalPaths {
            annotations,
            progress,
            hash,
        }) => Ok(ExternalPathReaderHost::build(
            widgets,
            annotations,
            progress,
            hash,
        )),
    }
}

/// The saved progress for a document opened under a [`HostOverride`], if any — the
/// override equivalent of [`saved_progress`], read before the reader (and thus its host)
/// exists. Kartoteka/Sputnik's own vault-linked "Read" already computes this the same way
/// today (loading the note first); this just does the same lookup from a bare vault root +
/// key, or a bare progress file path, with no in-memory vault/library object to reuse.
pub fn saved_progress_for_override(override_: &HostOverride) -> Option<fond_annot::Progress> {
    match override_ {
        HostOverride::Vault { root, key, .. } => {
            let library = fond_bib::Library::open(root).ok()?;
            library.load_note(key).ok().flatten()?.frontmatter.progress
        }
        HostOverride::ExternalPaths { progress, .. } => {
            let path = progress.as_ref()?;
            let text = fs::read_to_string(path).ok()?;
            serde_json::from_str(&text).ok()
        }
    }
}

/// Routes a document's annotations/progress/page-numbering to the exact vault note a
/// `fond_bib::Library` opened directly on `root` reads/writes — Kartoteka's own
/// `KartotekaReaderHost` (`kartoteka-ui-gtk/src/ui/app_window.rs`) does the identical
/// `load_note`/`write_note`/`load_annotations`/`write_annotations` dance; this is that same
/// shape, just running from a separate process with no in-memory `AppState` to reach into,
/// only the vault root and key Kartoteka/Sputnik hand over on the command line. Bookmarks
/// have no vault slot yet (a genuinely new, Pereplyot-only concept), so they still go
/// through the same content-hash-keyed local store `LocalReaderHost` uses — consistent
/// regardless of which app was used to open the file.
struct VaultReaderHost {
    widgets: Rc<Widgets>,
    library: fond_bib::Library,
    root: PathBuf,
    key: String,
    hash: String,
    sync: SidecarSync,
}

impl VaultReaderHost {
    fn build(
        widgets: &Rc<Widgets>,
        root: PathBuf,
        key: String,
        hash: String,
    ) -> Result<Rc<dyn ReaderHost>, String> {
        let library = fond_bib::Library::open(&root).map_err(|e| e.to_string())?;
        Ok(Rc::new(VaultReaderHost {
            widgets: widgets.clone(),
            library,
            root,
            key,
            hash,
            sync: SidecarSync::default(),
        }))
    }

    fn annotations_path(&self) -> PathBuf {
        self.root.join("annots").join(format!("{}.json", self.key))
    }

    /// Read-modify-write the note's frontmatter — the only two fields the reader touches,
    /// same as Kartoteka's own `KartotekaReaderHost::edit_note`. A missing note is created
    /// fresh (`Note::default()`) rather than silently dropping the write, matching
    /// Sputnik's `LibraryHandle::save_progress`'s `unwrap_or_default()`.
    fn edit_note(&self, f: impl FnOnce(&mut fond_bib::Note)) {
        if let Ok(mut note) = self
            .library
            .load_note(&self.key)
            .map(|n| n.unwrap_or_default())
        {
            f(&mut note);
            if let Err(e) = self.library.write_note(&self.key, &note) {
                fsutil::report_save_problem(
                    "the vault note",
                    &std::io::Error::other(e.to_string()),
                );
            }
        }
    }
}

impl ReaderHost for VaultReaderHost {
    fn citation(&self) -> Option<fond_read_gtk::Citation> {
        Some(fond_read_gtk::Citation {
            summary: None,
            key: Some(self.key.clone()),
            library: fond_read_gtk::LibraryState::In("Kartoteka"),
            bibtex: None,
            ris: None,
            save_as: None,
        })
    }

    fn load_annotations(&self) -> fond_annot::AnnotationSidecar {
        let report = self.sync.load(&self.annotations_path(), || {
            fond_annot::AnnotationSidecar::new(&self.key)
        });
        if let Some(w) = report.warning {
            self.notify(&w);
        }
        report.sidecar
    }

    fn save_annotations(
        &self,
        sidecar: &fond_annot::AnnotationSidecar,
    ) -> Result<Option<fond_annot::AnnotationSidecar>, String> {
        let saved = self.sync.save(&self.annotations_path(), sidecar)?;
        if saved.outside > 0 {
            self.notify(&merged_notice(saved.outside));
        }
        Ok(saved.merged)
    }

    fn save_progress(&self, progress: fond_annot::Progress) {
        crate::porog_status::progress(&self.hash, progress);
        self.edit_note(|note| note.frontmatter.progress = Some(progress));
    }

    fn page_label_override(&self) -> Option<fond_annot::PageLabelOverride> {
        self.library
            .load_note(&self.key)
            .ok()
            .flatten()
            .and_then(|note| note.frontmatter.page_label_override)
    }

    fn set_page_label_override(&self, value: Option<fond_annot::PageLabelOverride>) {
        self.edit_note(|note| note.frontmatter.page_label_override = value);
    }

    fn notify(&self, message: &str) {
        toast_anywhere(&self.widgets, message);
    }

    fn notify_action(&self, message: &str, label: &str, action: Rc<dyn Fn()>) {
        toast_action_anywhere(&self.widgets, message, label, action);
    }

    fn open_document(&self, path: &std::path::Path) {
        crate::ui::window::open_path(&self.widgets, path.to_path_buf());
    }

    fn load_bookmarks(&self) -> Vec<u32> {
        LocalMeta::load(&self.hash).bookmarks
    }

    fn save_bookmarks(&self, pages: &[u32]) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.bookmarks = pages.to_vec();
        meta.save(&self.hash);
    }

    fn reading_mode(&self) -> bool {
        LocalMeta::load(&self.hash).reading_mode
    }

    fn set_reading_mode(&self, on: bool) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.reading_mode = on;
        meta.save(&self.hash);
    }

    fn epub_paginated(&self) -> bool {
        LocalMeta::load(&self.hash).paginated
    }

    fn set_epub_paginated(&self, on: bool) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.paginated = on;
        meta.save(&self.hash);
    }

    fn position(&self) -> Option<(u32, f32)> {
        LocalMeta::load(&self.hash).position
    }

    fn save_position(&self, page: u32, fraction: f32) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.position = Some((page, fraction));
        meta.save(&self.hash);
    }

    fn pins(&self) -> Vec<(u32, [f32; 4], i32, i32)> {
        LocalMeta::load(&self.hash).pins
    }

    fn import_offered(&self) -> bool {
        LocalMeta::load(&self.hash).import_offered
    }

    fn set_import_offered(&self) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.import_offered = true;
        meta.save(&self.hash);
    }

    fn save_pins(&self, pins: &[(u32, [f32; 4], i32, i32)]) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.pins = pins.to_vec();
        meta.save(&self.hash);
    }

    fn citation_key(&self) -> Option<String> {
        Some(self.key.clone())
    }
}

/// Routes annotations/progress to exact file paths the caller (Sputnik, for a course
/// material) hands over directly, with no vault/key concept at all — a plain JSON
/// read/write at whatever path Sputnik's own `sputnik_core::Vault` already uses for that
/// hash (`annots/<hash>.json`, `material-progress/<hash>.json`), so a save shows up exactly
/// where Sputnik itself would have put it. Deliberately doesn't link `sputnik_core` to do
/// this — Sputnik's vault wrapper also git-commits each write
/// (`Vault::write_and_commit`), which a plain file write here can't replicate; the commit
/// catches up next time Sputnik itself opens that vault and finds the change. Not a
/// data-loss risk, just a commit-timing gap accepted as part of this design (see the repo's
/// handoff plan/CHANGELOG entry). Page-numbering override has no on-disk home in Sputnik's
/// material data model either way — `MaterialReaderHost` leaves it a no-op today, so this
/// does too.
struct ExternalPathReaderHost {
    widgets: Rc<Widgets>,
    annotations_path: PathBuf,
    progress_path: Option<PathBuf>,
    hash: String,
    sync: SidecarSync,
}

impl ExternalPathReaderHost {
    fn build(
        widgets: &Rc<Widgets>,
        annotations_path: PathBuf,
        progress_path: Option<PathBuf>,
        hash: String,
    ) -> Rc<dyn ReaderHost> {
        Rc::new(ExternalPathReaderHost {
            widgets: widgets.clone(),
            annotations_path,
            progress_path,
            hash,
            sync: SidecarSync::default(),
        })
    }
}

impl ReaderHost for ExternalPathReaderHost {
    fn citation(&self) -> Option<fond_read_gtk::Citation> {
        let citation = local_citation(&self.hash, None, fond_read_gtk::LibraryState::Unknown);
        (citation.summary.is_some() || citation.key.is_some()).then_some(citation)
    }

    fn load_annotations(&self) -> fond_annot::AnnotationSidecar {
        let report = self.sync.load(&self.annotations_path, || {
            fond_annot::AnnotationSidecar::new(&self.hash)
        });
        if let Some(w) = report.warning {
            self.notify(&w);
        }
        report.sidecar
    }

    fn save_annotations(
        &self,
        sidecar: &fond_annot::AnnotationSidecar,
    ) -> Result<Option<fond_annot::AnnotationSidecar>, String> {
        let saved = self.sync.save(&self.annotations_path, sidecar)?;
        if saved.outside > 0 {
            self.notify(&merged_notice(saved.outside));
        }
        Ok(saved.merged)
    }

    fn save_progress(&self, progress: fond_annot::Progress) {
        crate::porog_status::progress(&self.hash, progress);
        let Some(path) = &self.progress_path else {
            return;
        };
        if let Ok(json) = serde_json::to_string_pretty(&progress) {
            fsutil::save_reporting(path, json.as_bytes(), "your reading position");
        }
    }

    fn page_label_override(&self) -> Option<fond_annot::PageLabelOverride> {
        None
    }

    fn set_page_label_override(&self, _value: Option<fond_annot::PageLabelOverride>) {}

    fn notify(&self, message: &str) {
        toast_anywhere(&self.widgets, message);
    }

    fn notify_action(&self, message: &str, label: &str, action: Rc<dyn Fn()>) {
        toast_action_anywhere(&self.widgets, message, label, action);
    }

    fn open_document(&self, path: &std::path::Path) {
        crate::ui::window::open_path(&self.widgets, path.to_path_buf());
    }

    fn load_bookmarks(&self) -> Vec<u32> {
        LocalMeta::load(&self.hash).bookmarks
    }

    fn save_bookmarks(&self, pages: &[u32]) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.bookmarks = pages.to_vec();
        meta.save(&self.hash);
    }

    fn reading_mode(&self) -> bool {
        LocalMeta::load(&self.hash).reading_mode
    }

    fn set_reading_mode(&self, on: bool) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.reading_mode = on;
        meta.save(&self.hash);
    }

    fn epub_paginated(&self) -> bool {
        LocalMeta::load(&self.hash).paginated
    }

    fn set_epub_paginated(&self, on: bool) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.paginated = on;
        meta.save(&self.hash);
    }

    fn position(&self) -> Option<(u32, f32)> {
        LocalMeta::load(&self.hash).position
    }

    fn save_position(&self, page: u32, fraction: f32) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.position = Some((page, fraction));
        meta.save(&self.hash);
    }

    fn pins(&self) -> Vec<(u32, [f32; 4], i32, i32)> {
        LocalMeta::load(&self.hash).pins
    }

    fn import_offered(&self) -> bool {
        LocalMeta::load(&self.hash).import_offered
    }

    fn set_import_offered(&self) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.import_offered = true;
        meta.save(&self.hash);
    }

    fn save_pins(&self, pins: &[(u32, [f32; 4], i32, i32)]) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.pins = pins.to_vec();
        meta.save(&self.hash);
    }

    fn citation_key(&self) -> Option<String> {
        LocalMeta::load(&self.hash).citation_key
    }

    fn set_citation_key(&self, key: Option<String>) {
        let mut meta = LocalMeta::load(&self.hash);
        meta.citation_key = key;
        meta.save(&self.hash);
    }
}

static MARKDOWN_PENDING: std::sync::Mutex<Vec<(String, fond_annot::AnnotationSidecar)>> =
    std::sync::Mutex::new(Vec::new());
static MARKDOWN_RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Have the Markdown notes file brought up to date without making the editing that caused it wait
/// for the disk: the newest notes of each document are written on a worker thread, one file at a
/// time, and a burst of edits writes only the last.
fn queue_markdown(hash: &str, sidecar: &fond_annot::AnnotationSidecar) {
    use std::sync::atomic::Ordering;
    if crate::config::Config::load().markdown_folder.is_empty() {
        return;
    }
    {
        let mut pending = MARKDOWN_PENDING.lock().unwrap_or_else(|e| e.into_inner());
        pending.retain(|(h, _)| h != hash);
        pending.push((hash.to_string(), sidecar.clone()));
    }
    if MARKDOWN_RUNNING.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(|| loop {
        let next = MARKDOWN_PENDING
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pop();
        let Some((hash, sidecar)) = next else {
            MARKDOWN_RUNNING.store(false, Ordering::Release);
            let again = !MARKDOWN_PENDING
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .is_empty();
            if again && !MARKDOWN_RUNNING.swap(true, Ordering::AcqRel) {
                continue;
            }
            return;
        };
        if let Err(e) = write_markdown(&hash, &sidecar) {
            let message = format!("Couldn't update the Markdown notes: {e}");
            glib::MainContext::default().invoke(move || {
                fond_read_gtk::reader_host::toast_in_readers(&message);
            });
        }
    });
}

/// Bring the document's Markdown notes file up to date, if a folder for them is set.
pub fn write_markdown(hash: &str, sidecar: &fond_annot::AnnotationSidecar) -> Result<(), String> {
    let folder = crate::config::Config::load().markdown_folder;
    if folder.is_empty() {
        return Ok(());
    }
    let Some(entry) = fond_read_gtk::history::load()
        .into_iter()
        .find(|e| e.hash == hash)
    else {
        return Ok(());
    };
    let key = LocalMeta::load(hash).citation_key;
    crate::markdown_sync::write(
        std::path::Path::new(&folder),
        &crate::markdown_sync::Document {
            title: &entry.title,
            hash,
            citation_key: key.as_deref(),
            source: &entry.path,
        },
        sidecar,
    )
}

/// Write the Markdown notes of every document that has notes; how many were written.
pub fn write_all_markdown() -> usize {
    let mut written = 0;
    for entry in fond_read_gtk::history::load() {
        let path = data_dir()
            .join("annotations")
            .join(format!("{}.json", entry.hash));
        let Some(sidecar) = fs::read_to_string(&path)
            .ok()
            .and_then(|t| fond_annot::AnnotationSidecar::parse(&t, &path).ok())
        else {
            continue;
        };
        if sidecar.annotations.is_empty() {
            continue;
        }
        if write_markdown(&entry.hash, &sidecar).is_ok() {
            written += 1;
        }
    }
    written
}
