//! A record as BibTeX and as RIS, the two formats every reference manager imports (Zotero, JabRef,
//! Mendeley, EndNote, Kartoteka). Text stays UTF-8; only the characters each format treats as
//! syntax are escaped.

use super::{Kind, Record};

/// `{}` around a BibTeX value makes `{`, `}` and `\` syntax; the rest are TeX specials that would
/// otherwise reach the typesetter as commands.
fn bibtex_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\textbackslash{}"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '&' | '%' | '$' | '#' | '_' => {
                out.push('\\');
                out.push(c);
            }
            '~' => out.push_str("\\textasciitilde{}"),
            '^' => out.push_str("\\textasciicircum{}"),
            '\n' | '\r' | '\t' => out.push(' '),
            _ => out.push(c),
        }
    }
    out
}

/// Page ranges take BibTeX's en dash, `--`.
fn bibtex_pages(pages: &str) -> String {
    let pages = pages.trim().replace(['–', '—'], "-");
    match pages.split_once('-') {
        Some((a, b)) => format!("{}--{}", a.trim(), b.trim_start_matches('-').trim()),
        None => pages,
    }
}

/// A key BibTeX will accept: letters, digits and `-_:.` only.
fn bibtex_key(key: &str) -> String {
    let key: String = key
        .chars()
        .filter(|c| c.is_alphanumeric() || "-_:.".contains(*c))
        .collect();
    if key.is_empty() {
        "untitled".to_string()
    } else {
        key
    }
}

/// BibLaTeX reads `doi` and `eprint` verbatim, so a backslash there would be kept as one: only
/// the braces that would end the value early are left out.
const VERBATIM: [&str; 2] = ["doi", "eprint"];

fn single_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Record {
    /// This record as one BibTeX entry, keyed by `self.key`.
    pub fn to_bibtex(&self) -> String {
        let entry_type = match self.kind {
            Kind::Article => "article",
            Kind::Book => "book",
            Kind::Chapter => "incollection",
            Kind::Thesis => "phdthesis",
            Kind::Other => "misc",
        };
        let mut fields: Vec<(&str, String)> = Vec::new();
        let mut put = |name: &'static str, value: &str| {
            let value = single_line(value);
            if !value.is_empty() {
                fields.push((name, value));
            }
        };
        put("title", &self.title);
        put("author", &self.authors.join(" and "));
        put("editor", &self.editors.join(" and "));
        if let Some(year) = self.year {
            put("year", &year.to_string());
        }
        let container_field = match self.kind {
            Kind::Article => "journal",
            Kind::Chapter => "booktitle",
            Kind::Book => "series",
            Kind::Thesis | Kind::Other => "howpublished",
        };
        put(container_field, &self.container);
        put("volume", &self.volume);
        put("number", &self.issue);
        put(
            if self.kind == Kind::Thesis {
                "school"
            } else {
                "publisher"
            },
            &self.publisher,
        );
        put("address", &self.place);
        put("doi", &self.doi);
        put("isbn", &self.isbn);
        if !self.arxiv.is_empty() {
            put("eprint", &self.arxiv);
            put("archiveprefix", "arXiv");
        }
        let mut out = format!("@{entry_type}{{{},\n", bibtex_key(&self.key));
        for (name, value) in &fields {
            let value = if VERBATIM.contains(name) {
                value.replace(['{', '}', '\\'], "")
            } else {
                bibtex_escape(value)
            };
            out.push_str(&format!("  {name} = {{{value}}},\n"));
        }
        if !self.pages.trim().is_empty() {
            out.push_str(&format!(
                "  pages = {{{}}},\n",
                bibtex_escape(&bibtex_pages(&self.pages))
            ));
        }
        out.push_str("}\n");
        out
    }

    /// This record as one RIS entry (CRLF line ends, as the format asks).
    pub fn to_ris(&self) -> String {
        let ty = match self.kind {
            Kind::Article => "JOUR",
            Kind::Book => "BOOK",
            Kind::Chapter => "CHAP",
            Kind::Thesis => "THES",
            Kind::Other => "GEN",
        };
        let mut out = String::new();
        let mut line = |tag: &str, value: &str| {
            let value = single_line(value);
            if !value.is_empty() {
                out.push_str(&format!("{tag}  - {value}\r\n"));
            }
        };
        line("TY", ty);
        line("ID", &self.key);
        line("TI", &self.title);
        for author in &self.authors {
            line("AU", author);
        }
        for editor in &self.editors {
            line("ED", editor);
        }
        if let Some(year) = self.year {
            line("PY", &year.to_string());
        }
        line("T2", &self.container);
        line("VL", &self.volume);
        line("IS", &self.issue);
        let pages = self.pages.trim().replace(['–', '—'], "-");
        match pages.split_once('-') {
            Some((start, end)) => {
                line("SP", start.trim());
                line("EP", end.trim_start_matches('-').trim());
            }
            None => line("SP", &pages),
        }
        line("PB", &self.publisher);
        line("CY", &self.place);
        line("DO", &self.doi);
        line("SN", &self.isbn);
        if !self.arxiv.is_empty() {
            line("UR", &format!("https://arxiv.org/abs/{}", self.arxiv));
        }
        out.push_str("ER  - \r\n");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chapter() -> Record {
        Record {
            key: "wright2012".into(),
            kind: Kind::Chapter,
            title: "Faith & Reason: 100% {Certain}?".into(),
            authors: vec!["Wright, N. T.".into(), "Bird, Michael F.".into()],
            editors: vec!["Example, Ed".into()],
            year: Some(2012),
            container: "A Book of\nCollected Essays".into(),
            pages: "12–34".into(),
            publisher: "Example University Press".into(),
            place: "Exampleton".into(),
            doi: "10.1000/xyz_123".into(),
            ..Record::default()
        }
    }

    #[test]
    fn bibtex_escapes_what_bibtex_and_tex_treat_as_syntax() {
        let b = chapter().to_bibtex();
        assert!(b.starts_with("@incollection{wright2012,\n"), "{b}");
        assert!(
            b.contains("  title = {Faith \\& Reason: 100\\% \\{Certain\\}?},\n"),
            "{b}"
        );
        assert!(b.contains("  author = {Wright, N. T. and Bird, Michael F.},\n"));
        assert!(b.contains("  editor = {Example, Ed},\n"));
        assert!(b.contains("  booktitle = {A Book of Collected Essays},\n"));
        assert!(b.contains("  pages = {12--34},\n"));
        assert!(b.contains("  doi = {10.1000/xyz_123},\n"), "{b}");
        assert!(b.ends_with("}\n"));
    }

    #[test]
    fn bibtex_keeps_unicode_and_skips_empty_fields() {
        let r = Record {
            key: "dostoevsky".into(),
            kind: Kind::Book,
            title: "Братья Карамазовы".into(),
            authors: vec!["Достоевский, Фёдор".into()],
            ..Record::default()
        };
        let b = r.to_bibtex();
        assert!(b.contains("title = {Братья Карамазовы}"));
        assert!(!b.contains("year"));
        assert!(!b.contains("publisher"));
        assert!(!b.contains("pages"));
    }

    #[test]
    fn a_missing_or_unusable_key_still_makes_a_valid_entry() {
        let mut r = chapter();
        r.key = String::new();
        assert!(r.to_bibtex().starts_with("@incollection{untitled,"));
        r.key = "smith 2020, {x}".into();
        assert!(r.to_bibtex().starts_with("@incollection{smith2020x,"));
    }

    #[test]
    fn a_thesis_names_its_school_and_arxiv_is_an_eprint() {
        let r = Record {
            kind: Kind::Thesis,
            title: "T".into(),
            publisher: "Example University".into(),
            arxiv: "2101.00001".into(),
            ..Record::default()
        };
        let b = r.to_bibtex();
        assert!(b.starts_with("@phdthesis{"));
        assert!(b.contains("school = {Example University}"));
        assert!(!b.contains("publisher"));
        assert!(b.contains("eprint = {2101.00001}"));
        assert!(b.contains("archiveprefix = {arXiv}"));
    }

    #[test]
    fn ris_has_one_tag_per_line_and_splits_the_page_range() {
        let ris = chapter().to_ris();
        let lines: Vec<&str> = ris.split("\r\n").collect();
        assert_eq!(lines[0], "TY  - CHAP");
        assert!(lines.contains(&"ID  - wright2012"));
        assert!(lines.contains(&"AU  - Wright, N. T."));
        assert!(lines.contains(&"AU  - Bird, Michael F."));
        assert!(lines.contains(&"ED  - Example, Ed"));
        assert!(lines.contains(&"PY  - 2012"));
        assert!(lines.contains(&"T2  - A Book of Collected Essays"));
        assert!(lines.contains(&"SP  - 12"));
        assert!(lines.contains(&"EP  - 34"));
        assert!(lines.contains(&"TI  - Faith & Reason: 100% {Certain}?"));
        assert!(ris.ends_with("ER  - \r\n"));
        assert!(!ris.contains("\n\n"));
    }

    #[test]
    fn a_single_page_is_a_start_page_only() {
        let mut r = chapter();
        r.pages = "7".into();
        let ris = r.to_ris();
        assert!(ris.contains("SP  - 7\r\n"));
        assert!(!ris.contains("EP  -"));
        assert!(r.to_bibtex().contains("pages = {7}"));
    }
}
