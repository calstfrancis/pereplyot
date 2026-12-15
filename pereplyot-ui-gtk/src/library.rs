//! The Library: documents intentionally kept, separate from History's shared,
//! cross-app-populated log (`fond_read_gtk::history`). Nothing lands here except via an
//! explicit "Add to Library" from a History row — and, unlike History, this is
//! Pereplyot-private, so it stays resolved through the normal sandbox-relative data dir.
//! Entries can be filed on named shelves.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use fond_read_gtk::fsutil::{self, Loaded};
use fond_read_gtk::history::DocKind;

fn data_dir() -> PathBuf {
    glib::user_data_dir().join("pereplyot")
}

fn library_path() -> PathBuf {
    data_dir().join("library.json")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryEntry {
    pub hash: String,
    pub path: PathBuf,
    pub title: String,
    pub kind: DocKind,
    pub added_at: chrono::DateTime<chrono::Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shelf: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Library {
    #[serde(default)]
    shelves: Vec<String>,
    #[serde(default)]
    entries: Vec<LibraryEntry>,
}

/// The on-disk file was a bare array of entries before shelves existed.
#[derive(Deserialize)]
#[serde(untagged)]
enum OnDisk {
    Current(Library),
    Legacy(Vec<LibraryEntry>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Added,
    Title,
}

fn parse(text: &str) -> Option<Library> {
    serde_json::from_str::<OnDisk>(text).ok().map(|d| match d {
        OnDisk::Current(l) => l,
        OnDisk::Legacy(entries) => Library {
            shelves: Vec::new(),
            entries,
        },
    })
}

impl Library {
    /// A library file other than this computer's own, such as a backup's.
    pub fn read(path: &Path) -> Option<Library> {
        parse(&std::fs::read_to_string(path).ok()?)
    }

    /// Take in the documents and shelves of `other` that this library lacks, saving if any;
    /// returns how many documents were added.
    pub fn merge_from(&mut self, other: &Library) -> usize {
        self.change(|l| {
            let added = l.union(other);
            (added, true)
        })
    }

    /// Add what `other` has and this lacks: shelves by name, documents by hash. Nothing is
    /// removed. Returns how many documents were added.
    pub fn union(&mut self, other: &Library) -> usize {
        let mut added = 0;
        for shelf in &other.shelves {
            if !self.shelf_exists(shelf) {
                self.shelves.push(shelf.clone());
            }
        }
        for entry in &other.entries {
            if !self.contains(&entry.hash) {
                self.entries.push(entry.clone());
                added += 1;
            }
        }
        added
    }

    pub fn load() -> Library {
        Self::load_from(&library_path())
    }

    fn load_from(path: &Path) -> Library {
        match fsutil::load_checked(path, parse) {
            Loaded::Ok(l) => l,
            Loaded::Missing => Library::default(),
            Loaded::Corrupt {
                recovered_from_backup,
                ..
            } => recovered_from_backup.unwrap_or_default(),
        }
    }

    /// The library as the file holds it now. The file may have changed since this copy was read:
    /// the data folder can be shared with another computer. When the file can't be read, this
    /// copy is the best there is.
    fn reread(&self, path: &Path) -> Library {
        match fsutil::load_checked(path, parse) {
            Loaded::Ok(l) => l,
            _ => self.clone(),
        }
    }

    /// Read the file again, so changes made elsewhere show. Whether anything differs.
    pub fn refresh(&mut self) -> bool {
        let fresh = self.reread(&library_path());
        let differs = serde_json::to_string(&fresh).ok() != serde_json::to_string(self).ok();
        *self = fresh;
        differs
    }

    /// Apply one change to the library as the file holds it now, not to this copy, so a change
    /// made on another computer since this copy was read isn't saved over. `f` says whether it
    /// changed anything.
    fn change<R>(&mut self, f: impl FnOnce(&mut Library) -> (R, bool)) -> R {
        self.change_at(&library_path(), f)
    }

    fn change_at<R>(&mut self, path: &Path, f: impl FnOnce(&mut Library) -> (R, bool)) -> R {
        let mut fresh = self.reread(path);
        let (result, changed) = f(&mut fresh);
        if changed {
            fresh.save_to(path);
        }
        *self = fresh;
        result
    }

    fn save_to(&self, path: &Path) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            fsutil::save_reporting(path, json.as_bytes(), "the Library");
        }
    }

    pub fn entries(&self) -> &[LibraryEntry] {
        &self.entries
    }

    /// Entries on `shelf` (`None` = every entry), in the requested order.
    pub fn view(&self, shelf: Option<&str>, sort: Sort) -> Vec<LibraryEntry> {
        let mut v: Vec<LibraryEntry> = self
            .entries
            .iter()
            .filter(|e| shelf.map_or(true, |s| e.shelf.as_deref() == Some(s)))
            .cloned()
            .collect();
        match sort {
            Sort::Added => v.sort_by_key(|e| std::cmp::Reverse(e.added_at)),
            Sort::Title => v.sort_by_key(|e| e.title.to_lowercase()),
        }
        v
    }

    pub fn shelves(&self) -> &[String] {
        &self.shelves
    }

    /// The shelf a document is on, if it is in the Library and on one.
    pub fn shelf_of(&self, hash: &str) -> Option<String> {
        self.entries
            .iter()
            .find(|e| e.hash == hash)
            .and_then(|e| e.shelf.clone())
    }

    pub fn count_on(&self, shelf: &str) -> usize {
        self.entries
            .iter()
            .filter(|e| e.shelf.as_deref() == Some(shelf))
            .count()
    }

    pub fn contains(&self, hash: &str) -> bool {
        self.entries.iter().any(|e| e.hash == hash)
    }

    /// No-op if `entry.hash` is already in the library — added-once semantics, not a
    /// most-recently-added reorder the way History's `touch` is.
    pub fn add(&mut self, entry: LibraryEntry) {
        self.change(|l| ((), l.add_here(entry)))
    }

    fn add_here(&mut self, entry: LibraryEntry) -> bool {
        if self.contains(&entry.hash) {
            return false;
        }
        self.entries.push(entry);
        true
    }

    pub fn remove(&mut self, hash: &str) {
        self.change(|l| ((), l.remove_here(hash)))
    }

    fn remove_here(&mut self, hash: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.hash != hash);
        self.entries.len() != before
    }

    /// Adds a shelf; false if the name is blank or already taken (case-insensitively).
    pub fn add_shelf(&mut self, name: &str) -> bool {
        self.change(|l| {
            let added = l.add_shelf_here(name);
            (added, added)
        })
    }

    fn add_shelf_here(&mut self, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() || self.shelf_exists(name) {
            return false;
        }
        self.shelves.push(name.to_string());
        true
    }

    pub fn rename_shelf(&mut self, old: &str, new: &str) -> bool {
        self.change(|l| {
            let renamed = l.rename_shelf_here(old, new);
            (renamed, renamed)
        })
    }

    fn rename_shelf_here(&mut self, old: &str, new: &str) -> bool {
        let new = new.trim();
        if new.is_empty() || (!old.eq_ignore_ascii_case(new) && self.shelf_exists(new)) {
            return false;
        }
        let Some(slot) = self.shelves.iter_mut().find(|s| *s == old) else {
            return false;
        };
        *slot = new.to_string();
        for e in self
            .entries
            .iter_mut()
            .filter(|e| e.shelf.as_deref() == Some(old))
        {
            e.shelf = Some(new.to_string());
        }
        true
    }

    /// Deleting a shelf keeps its documents; they just become unshelved.
    pub fn delete_shelf(&mut self, name: &str) {
        self.change(|l| ((), l.delete_shelf_here(name)))
    }

    fn delete_shelf_here(&mut self, name: &str) -> bool {
        let before = self.shelves.len();
        self.shelves.retain(|s| s != name);
        let mut changed = self.shelves.len() != before;
        for e in self
            .entries
            .iter_mut()
            .filter(|e| e.shelf.as_deref() == Some(name))
        {
            e.shelf = None;
            changed = true;
        }
        changed
    }

    pub fn set_shelf(&mut self, hash: &str, shelf: Option<&str>) {
        self.change(|l| ((), l.set_shelf_here(hash, shelf)))
    }

    fn set_shelf_here(&mut self, hash: &str, shelf: Option<&str>) -> bool {
        match self.entries.iter_mut().find(|e| e.hash == hash) {
            Some(e) if e.shelf.as_deref() != shelf => {
                e.shelf = shelf.map(str::to_string);
                true
            }
            _ => false,
        }
    }

    fn shelf_exists(&self, name: &str) -> bool {
        self.shelves.iter().any(|s| s.eq_ignore_ascii_case(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(hash: &str, title: &str) -> LibraryEntry {
        LibraryEntry {
            hash: hash.into(),
            path: PathBuf::from("/x.pdf"),
            title: title.into(),
            kind: DocKind::Pdf,
            added_at: chrono::Utc::now(),
            shelf: None,
        }
    }

    fn lib() -> Library {
        let mut l = Library::default();
        l.entries.push(entry("a", "Zebra"));
        l.entries.push(entry("b", "apple"));
        l
    }

    #[test]
    fn legacy_array_loads() {
        let json = serde_json::to_string(&vec![entry("a", "A")]).unwrap();
        let parsed: OnDisk = serde_json::from_str(&json).unwrap();
        assert!(matches!(parsed, OnDisk::Legacy(v) if v.len() == 1));
    }

    #[test]
    fn shelves_filter_and_sort() {
        let mut l = lib();
        l.shelves.push("Course".into());
        l.entries[0].shelf = Some("Course".into());
        assert_eq!(l.view(Some("Course"), Sort::Title).len(), 1);
        let all = l.view(None, Sort::Title);
        assert_eq!(all[0].title, "apple");
    }

    #[test]
    fn rename_moves_entries_and_delete_keeps_them() {
        let mut l = lib();
        assert!(l.shelves.is_empty());
        l.shelves.push("Old".into());
        l.entries[0].shelf = Some("Old".into());
        assert!(l.rename_shelf_here("Old", "New"));
        assert_eq!(l.entries[0].shelf.as_deref(), Some("New"));
        l.delete_shelf_here("New");
        assert!(l.shelves.is_empty());
        assert_eq!(l.entries.len(), 2);
        assert!(l.entries[0].shelf.is_none());
    }

    #[test]
    fn duplicate_shelf_names_are_refused() {
        let mut l = lib();
        l.shelves.push("Course".into());
        assert!(!l.add_shelf_here("course"));
        assert!(!l.add_shelf_here("  "));
    }

    fn scratch(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("pereplyot-library-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.join("library.json")
    }

    #[test]
    fn a_change_keeps_what_another_computer_added_meanwhile() {
        let path = scratch("other-computer");
        let mut here = lib();
        here.save_to(&path);
        // The other computer adds a document and a shelf; the synced file now has them.
        let mut there = Library::load_from(&path);
        there.add_shelf_here("Seminar");
        there.add_here(entry("c", "From the other computer"));
        there.save_to(&path);
        // This computer, still holding its old copy, files a document on a shelf of its own.
        here.change_at(&path, |l| {
            l.add_shelf_here("Course");
            ((), l.set_shelf_here("a", Some("Course")))
        });
        let saved = Library::load_from(&path);
        assert!(saved.contains("c"));
        assert!(saved.shelf_exists("Seminar"));
        assert_eq!(saved.shelf_of("a").as_deref(), Some("Course"));
        assert!(here.contains("c"), "the copy on screen catches up too");
    }

    #[test]
    fn removing_here_removes_only_that_document() {
        let path = scratch("remove");
        lib().save_to(&path);
        let mut there = Library::load_from(&path);
        there.add_here(entry("c", "New"));
        there.save_to(&path);
        let mut here = lib();
        here.change_at(&path, |l| ((), l.remove_here("a")));
        let saved = Library::load_from(&path);
        assert!(!saved.contains("a"));
        assert!(saved.contains("b") && saved.contains("c"));
    }

    #[test]
    fn nothing_is_written_when_nothing_changed() {
        let path = scratch("unchanged");
        let mut here = lib();
        here.change_at(&path, |l| ((), l.add_here(entry("a", "Zebra again"))));
        assert!(!path.exists());
    }

    #[test]
    fn an_unreadable_file_leaves_this_copy_to_work_from() {
        let path = scratch("unreadable");
        std::fs::create_dir(&path).unwrap();
        let here = lib();
        assert_eq!(here.reread(&path).entries.len(), 2);
    }

    #[test]
    fn union_adds_and_never_removes() {
        let mut a = lib();
        let mut b = Library::default();
        b.shelves.push("course".into());
        b.entries.push(entry("b", "apple"));
        b.entries.push(entry("z", "New"));
        a.shelves.push("Course".into());
        assert_eq!(a.union(&b), 1);
        assert_eq!(a.entries.len(), 3);
        assert_eq!(a.shelves, vec!["Course".to_string()]);
    }
}
