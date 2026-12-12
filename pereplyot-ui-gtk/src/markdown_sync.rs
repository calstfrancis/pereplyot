use std::path::{Path, PathBuf};

use fond_annot::{Annotation, AnnotationKind, AnnotationSidecar};

pub struct Document<'a> {
    pub title: &'a str,
    pub hash: &'a str,
    pub citation_key: Option<&'a str>,
    pub source: &'a Path,
}

pub fn block_id(annotation_id: &str) -> String {
    let id: String = annotation_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    format!("annot-{id}")
}

fn file_stem(title: &str, hash: &str) -> String {
    let clean: String = title
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '#' | '^' | '[' | ']' => ' ',
            c => c,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let clean: String = clean.chars().take(80).collect();
    if clean.is_empty() {
        hash.chars().take(12).collect()
    } else {
        clean
    }
}

pub fn path_for(folder: &Path, title: &str, hash: &str) -> PathBuf {
    folder.join(format!("{}.md", file_stem(title, hash)))
}

/// Whether the file at `path` is the one this program writes for `hash` (it names the document in
/// its front matter), as opposed to somebody's own note that happens to share the name.
fn is_ours(path: &Path, hash: &str) -> bool {
    head(path).contains(&format!("pereplyot-hash: {}", yaml(hash)))
}

fn head(path: &Path) -> String {
    use std::io::Read;
    let Ok(mut file) = std::fs::File::open(path) else {
        return String::new();
    };
    let mut head = vec![0u8; 2048];
    let n = file.read(&mut head).unwrap_or(0);
    String::from_utf8_lossy(&head[..n]).into_owned()
}

/// Where to write the notes for a document: `Title.md`, unless that name already belongs to a
/// file that is not ours (another document with the same title, or the user's own note), in
/// which case the first characters of the content hash are added to the name.
pub fn resolve_path(folder: &Path, title: &str, hash: &str) -> PathBuf {
    let plain = path_for(folder, title, hash);
    if !plain.exists() || is_ours(&plain, hash) {
        return plain;
    }
    let short: String = hash
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(8)
        .collect();
    folder.join(format!("{} ({short}).md", file_stem(title, hash)))
}

fn locator(a: &Annotation) -> String {
    match (
        fond_read_gtk::page_label_of(a),
        a.page,
        a.chapter.as_deref(),
    ) {
        (Some(label), _, _) => format!("p. {label}"),
        (None, Some(p), _) => format!("p. {p}"),
        (None, None, Some(c)) => Path::new(c)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| c.to_string()),
        _ => String::new(),
    }
}

fn quote_lines(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

fn yaml(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn render(doc: &Document, sidecar: &AnnotationSidecar) -> String {
    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!("title: {}\n", yaml(doc.title)));
    if let Some(key) = doc.citation_key {
        out.push_str(&format!("citekey: {}\n", yaml(key)));
    }
    out.push_str(&format!("pereplyot-hash: {}\n", yaml(doc.hash)));
    out.push_str(&format!(
        "source: {}\n",
        yaml(&doc.source.to_string_lossy())
    ));
    out.push_str("---\n\n");
    out.push_str(&format!("# {}\n\n", doc.title));
    out.push_str(
        "<!-- Written by Pereplyot each time the notes change; edits here are overwritten. \
         The ^annot-… ids stay the same, so links to them keep working. -->\n\n",
    );

    let mut order: Vec<&Annotation> = sidecar.annotations.iter().collect();
    order.sort_by(|a, b| {
        let key = |x: &Annotation| (x.page.unwrap_or(u32::MAX), x.created.clone());
        key(a).cmp(&key(b))
    });
    for a in order {
        let link = fond_read_gtk::deeplink::build(&fond_read_gtk::deeplink::DeepLink {
            hash: doc.hash.to_string(),
            annotation: Some(a.id.clone()),
            page: a.page,
        });
        let mut lines: Vec<String> = Vec::new();
        let kind = match a.kind {
            AnnotationKind::Area => Some("figure"),
            _ => None,
        };
        if let Some(snippet) = a.snippet.as_deref().filter(|s| !s.trim().is_empty()) {
            let mut text = quote_lines(snippet);
            if let (Some(kind), Some(first)) = (kind, text.first_mut()) {
                *first = format!("({kind}) {first}");
            }
            lines.extend(text);
        }
        let place = locator(a);
        let cite = if place.is_empty() {
            format!("[↗]({link})")
        } else {
            format!("— {place} [↗]({link})")
        };
        if lines.is_empty() {
            lines.push(cite);
        } else {
            let last = lines.len() - 1;
            lines[last] = format!("{} {cite}", lines[last]);
        }
        let mut body: Vec<String> = lines.into_iter().map(|l| format!("> {l}")).collect();
        if let Some(note) = a.note.as_deref().filter(|n| !n.trim().is_empty()) {
            body.push(">".to_string());
            for l in quote_lines(note) {
                body.push(format!("> {l}"));
            }
        }
        let tags: Vec<String> = a
            .tags()
            .into_iter()
            .map(|t| format!("#{}", t.trim_start_matches('#').replace(' ', "-")))
            .collect();
        if !tags.is_empty() {
            body.push(format!("> {}", tags.join(" ")));
        }
        let last = body.len() - 1;
        body[last] = format!("{} ^{}", body[last], block_id(&a.id));
        out.push_str(&body.join("\n"));
        out.push_str("\n\n");
    }
    out
}

pub fn write(folder: &Path, doc: &Document, sidecar: &AnnotationSidecar) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let path = resolve_path(folder, doc.title, doc.hash);
    let first_time_here = !path.exists();
    fond_read_gtk::fsutil::write_atomic(&path, render(doc, sidecar).as_bytes())
        .map_err(|e| e.to_string())?;
    if first_time_here {
        remove_renamed(folder, doc.hash, doc.title, &path);
    }
    Ok(())
}

/// The document's notes written under an earlier title are ours and now stale: remove them. Only
/// looked for when a file is created, so an ordinary save never reads the folder through.
fn remove_renamed(folder: &Path, hash: &str, title: &str, current: &Path) {
    let title_line = format!("title: {}\n", yaml(title));
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path == current || path.extension().map_or(true, |e| e != "md") {
            continue;
        }
        // A copy the person made themselves still carries the current title; leave it.
        if entry.metadata().is_ok_and(|m| m.is_file())
            && is_ours(&path, hash)
            && !head(&path).contains(&title_line)
        {
            let _ = std::fs::remove_file(&path);
            let _ = std::fs::remove_file(path.with_extension("md.bak"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sidecar(json: &str) -> AnnotationSidecar {
        AnnotationSidecar::parse(json, Path::new("t.json")).unwrap()
    }

    #[test]
    fn each_annotation_is_a_quote_block_that_ends_with_its_own_block_id() {
        let sc = sidecar(
            r#"{"schema":1,"key":"k","annotations":[
              {"id":"hl-1","kind":"highlight","page":12,"snippet":"A line\nof text","note":"Check this","created":"2026-01-01"},
              {"id":"n 2","kind":"note","page":3,"note":"Remember"}
            ]}"#,
        );
        let doc = Document {
            title: "On Things",
            hash: "abc",
            citation_key: Some("smith2020"),
            source: Path::new("/books/on-things.pdf"),
        };
        let out = render(&doc, &sc);
        assert!(
            out.starts_with("---\ntitle: \"On Things\"\ncitekey: \"smith2020\"\n"),
            "{out}"
        );
        assert!(out.contains("> Remember"), "{out}");
        assert!(out.contains("^annot-n-2\n"), "{out}");
        assert!(
            out.contains("> A line\n> of text — p. 12 [↗](pereplyot://open?hash=abc&annotation=hl-1&page=12)\n>\n> Check this ^annot-hl-1\n"),
            "{out}"
        );
        assert!(
            out.find("Remember").unwrap() < out.find("A line").unwrap(),
            "in page order"
        );
    }

    #[test]
    fn the_file_name_is_safe_and_falls_back_to_the_hash() {
        assert_eq!(
            path_for(Path::new("/n"), "A: b/c?", "h"),
            PathBuf::from("/n/A b c.md")
        );
        assert_eq!(
            path_for(Path::new("/n"), "///", "0123456789abcdef"),
            PathBuf::from("/n/0123456789ab.md")
        );
    }

    #[test]
    fn writing_replaces_the_file_in_place_with_the_current_notes() {
        let dir = std::env::temp_dir().join(format!("pp-md-{}", std::process::id()));
        let doc = Document {
            title: "Book",
            hash: "h",
            citation_key: None,
            source: Path::new("/b.pdf"),
        };
        let one = sidecar(
            r#"{"schema":1,"key":"k","annotations":[{"id":"a","kind":"highlight","page":1,"snippet":"first"}]}"#,
        );
        write(&dir, &doc, &one).unwrap();
        let two = sidecar(
            r#"{"schema":1,"key":"k","annotations":[{"id":"b","kind":"highlight","page":1,"snippet":"second"}]}"#,
        );
        write(&dir, &doc, &two).unwrap();
        let text = std::fs::read_to_string(dir.join("Book.md")).unwrap();
        assert!(text.contains("second") && !text.contains("first"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_note_that_is_not_ours_is_never_overwritten() {
        let dir = std::env::temp_dir().join(format!("pp-md-own-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Book.md"), "my own thoughts\n").unwrap();
        let doc = |hash| Document {
            title: "Book",
            hash,
            citation_key: None,
            source: Path::new("/b.pdf"),
        };
        let sc = sidecar(
            r#"{"schema":1,"key":"k","annotations":[{"id":"a","kind":"highlight","page":1,"snippet":"quoted"}]}"#,
        );
        write(&dir, &doc("abcdef012345"), &sc).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("Book.md")).unwrap(),
            "my own thoughts\n"
        );
        assert!(std::fs::read_to_string(dir.join("Book (abcdef01).md"))
            .unwrap()
            .contains("quoted"));
        write(&dir, &doc("abcdef012345"), &sc).unwrap();
        write(&dir, &doc("999999999999"), &sc).unwrap();
        assert!(dir.join("Book (99999999).md").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_renamed_document_does_not_leave_its_old_file_behind() {
        let dir = std::env::temp_dir().join(format!("pp-md-rename-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Someone else.md"), "unrelated\n").unwrap();
        let sc = sidecar(
            r#"{"schema":1,"key":"k","annotations":[{"id":"a","kind":"highlight","page":1,"snippet":"q"}]}"#,
        );
        let doc = |title| Document {
            title,
            hash: "feedface",
            citation_key: None,
            source: Path::new("/b.pdf"),
        };
        write(&dir, &doc("Old Title"), &sc).unwrap();
        write(&dir, &doc("New Title"), &sc).unwrap();
        assert!(dir.join("New Title.md").is_file());
        assert!(!dir.join("Old Title.md").exists());
        assert!(dir.join("Someone else.md").is_file());
        assert!(!dir.join("Old Title.md.bak").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_copy_the_person_made_is_left_alone() {
        let dir = std::env::temp_dir().join(format!("pp-md-copy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let sc = sidecar(
            r#"{"schema":1,"key":"k","annotations":[{"id":"a","kind":"highlight","page":1,"snippet":"q"}]}"#,
        );
        let doc = Document {
            title: "Book",
            hash: "c0ffee",
            citation_key: None,
            source: Path::new("/b.pdf"),
        };
        write(&dir, &doc, &sc).unwrap();
        std::fs::copy(dir.join("Book.md"), dir.join("Book copy.md")).unwrap();
        std::fs::remove_file(dir.join("Book.md")).unwrap();
        write(&dir, &doc, &sc).unwrap();
        assert!(dir.join("Book copy.md").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
