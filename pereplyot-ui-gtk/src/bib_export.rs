//! `Record::to_bibtex`/`to_ris` read back by Kartoteka's own parsers (`fond-bib`), which
//! `pereplyot-core` doesn't link: what Pereplyot writes, another reference manager can import.

use pereplyot_core::record::{Kind, Record};

fn sample() -> Record {
    Record {
        key: "author2019".into(),
        kind: Kind::Article,
        title: "On Faith & Reason: 100% {Certain}?".into(),
        authors: vec!["Author, Alice".into(), "Writer, Bob B.".into()],
        year: Some(2019),
        container: "Journal of Examples".into(),
        volume: "12".into(),
        issue: "3".into(),
        pages: "45–67".into(),
        doi: "10.1000/example_1".into(),
        ..Record::default()
    }
}

#[test]
fn kartotekas_bibtex_reader_reads_back_what_we_write() {
    let entries = fond_bib::entry::parse_bibtex(&sample().to_bibtex()).expect("parses");
    assert_eq!(entries.len(), 1);
    let e = &entries[0];
    assert_eq!(e.key(), "author2019");
    assert_eq!(
        e.title().map(|t| t.to_string()).as_deref(),
        Some("On Faith & Reason: 100% {Certain}?")
    );
    let authors: Vec<String> = e
        .authors()
        .unwrap_or_default()
        .iter()
        .map(|p| format!("{}, {}", p.name, p.given_name.clone().unwrap_or_default()))
        .collect();
    assert_eq!(authors, ["Author, Alice", "Writer, Bob B."]);
    assert_eq!(e.date_any().map(|d| d.year), Some(2019));
    assert_eq!(e.doi(), Some("10.1000/example_1"));
}

#[test]
fn kartotekas_ris_reader_reads_back_what_we_write() {
    let works = fond_bib::records::parse_ris(&sample().to_ris()).expect("parses");
    assert_eq!(works.len(), 1);
    let w = &works[0];
    assert_eq!(w.kind, Some(fond_bib::records::Kind::Article));
    assert_eq!(w.title, "On Faith & Reason: 100% {Certain}?");
    let authors: Vec<(String, String)> = w
        .creators
        .iter()
        .map(|c| (c.family.clone(), c.given.clone()))
        .collect();
    assert_eq!(
        authors,
        [
            ("Author".to_string(), "Alice".to_string()),
            ("Writer".to_string(), "Bob B.".to_string())
        ]
    );
    assert_eq!(w.date, "2019");
    assert_eq!(w.container, "Journal of Examples");
    assert_eq!((w.volume.as_str(), w.issue.as_str()), ("12", "3"));
    assert_eq!(w.pages, "45-67");
    assert_eq!(w.doi, "10.1000/example_1");
}
