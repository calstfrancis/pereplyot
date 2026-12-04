//! Page numbers as a reader sees them: the number printed on the page, with the file's own count
//! from 1 alongside when the two differ — "iv (4)". The same convention is typed back: "iv" or
//! "12" means the printed page, "(14)" means the fourteenth page of the file.

/// Lower-case roman numerals, for the front matter before a book's page 1.
pub fn roman(mut n: u32) -> String {
    const PARTS: [(u32, &str); 13] = [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ];
    let mut out = String::new();
    for (value, part) in PARTS {
        while n >= value {
            out.push_str(part);
            n -= value;
        }
    }
    out
}

/// The labels a reader's own numbering gives: `start_page` carries `start_label` and the pages
/// around it count on from it, back to the page numbered 1; the front matter before that is
/// numbered i, ii, iii.
pub fn from_override(ov: &fond_annot::PageLabelOverride, count: u16) -> Vec<Option<String>> {
    (1..=count as u32)
        .map(|file| Some(override_label(ov, file)))
        .collect()
}

/// What a reader's own numbering calls 1-based file page `file`.
pub fn override_label(ov: &fond_annot::PageLabelOverride, file: u32) -> String {
    let n = ov.start_label + file as i64 - ov.start_page as i64;
    if n >= 1 {
        n.to_string()
    } else {
        roman(file)
    }
}

/// The file page numbered 1 under a reader's own numbering, where there is one.
pub fn first_numbered(ov: &fond_annot::PageLabelOverride) -> Option<u32> {
    u32::try_from(ov.start_page as i64 - ov.start_label + 1)
        .ok()
        .filter(|&p| p >= 1)
}

/// The labels to show: the reader's own numbering if they set one (they set it because the
/// document's was missing or wrong), else the document's, else none.
pub fn resolve(
    native: &[Option<String>],
    ov: Option<fond_annot::PageLabelOverride>,
    count: u16,
) -> Vec<Option<String>> {
    match ov {
        Some(ov) => from_override(&ov, count),
        None if native.iter().any(|l| l.is_some()) => native.to_vec(),
        None => vec![None; count as usize],
    }
}

/// The printed number of 1-based file page `page`, or the file number where there is none.
pub fn label(labels: &[Option<String>], page: u32) -> String {
    labels
        .get(page.wrapping_sub(1) as usize)
        .and_then(|l| l.as_deref())
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| page.to_string())
}

/// Whether any page's printed number differs from its place in the file.
pub fn differs(labels: &[Option<String>]) -> bool {
    labels
        .iter()
        .enumerate()
        .any(|(i, l)| l.as_deref().is_some_and(|l| l != (i + 1).to_string()))
}

/// "iv (4)": the printed number, then the file's where it differs. Just "4" otherwise.
pub fn name(labels: &[Option<String>], page: u32) -> String {
    let printed = label(labels, page);
    let file = page.to_string();
    if printed == file {
        file
    } else {
        format!("{printed} ({file})")
    }
}

/// A file page typed as "(14)" or "#14", 1-based.
fn file_page(text: &str) -> Option<u32> {
    let inner = text
        .strip_prefix('(')
        .and_then(|t| t.strip_suffix(')'))
        .or_else(|| text.strip_prefix('#'))?;
    inner.trim().parse().ok()
}

/// The 1-based file page that `text` names: a file page in brackets, a printed number (exact,
/// then ignoring case), or a bare number where no page is printed with it.
pub fn find(labels: &[Option<String>], count: u32, text: &str) -> Option<u32> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    if let Some(n) = file_page(text) {
        return (1..=count).contains(&n).then_some(n);
    }
    let at = |i: usize| Some(i as u32 + 1).filter(|&p| p <= count);
    if let Some(i) = labels.iter().position(|l| l.as_deref() == Some(text)) {
        return at(i);
    }
    let lower = text.to_lowercase();
    if let Some(i) = labels
        .iter()
        .position(|l| l.as_deref().is_some_and(|l| l.to_lowercase() == lower))
    {
        return at(i);
    }
    text.parse::<u32>().ok().filter(|n| (1..=count).contains(n))
}

/// The pages a range like "12-30, iv, (5), 45-" names, 1-based, in order and without repeats.
/// Numbers are as printed; a file page goes in brackets. The error says what is wrong, for the
/// reader rather than for a log.
pub fn parse_ranges(spec: &str, labels: &[Option<String>], count: u32) -> Result<Vec<u32>, String> {
    let mut out: Vec<u32> = Vec::new();
    let parts: Vec<&str> = spec
        .split([',', ';'])
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    if parts.is_empty() {
        return Err("Type the pages to print, like 12-30".to_string());
    }
    let missing = |t: &str| format!("No page “{t}” in this document");
    for part in parts {
        let (from, to) = match find(labels, count, part) {
            Some(p) => (p, p),
            None => split_range(part, labels, count).ok_or_else(|| {
                match part.split_once(['-', '–']) {
                    Some((a, b)) => {
                        let (a, b) = (a.trim(), b.trim());
                        if !a.is_empty() && find(labels, count, a).is_none() {
                            missing(a)
                        } else {
                            missing(b)
                        }
                    }
                    None => missing(part),
                }
            })??,
        };
        for n in from..=to {
            if !out.contains(&n) {
                out.push(n);
            }
        }
    }
    Ok(out)
}

/// "a-b" with either end optional, trying each dash so a printed number that itself holds a
/// dash ("A-3") still works. `Some(Err)` is a range that reads but runs backwards.
fn split_range(
    part: &str,
    labels: &[Option<String>],
    count: u32,
) -> Option<Result<(u32, u32), String>> {
    for (i, c) in part.char_indices().filter(|(_, c)| *c == '-' || *c == '–') {
        let (a, b) = (part[..i].trim(), part[i + c.len_utf8()..].trim());
        let from = if a.is_empty() {
            Some(1)
        } else {
            find(labels, count, a)
        };
        let to = if b.is_empty() {
            Some(count)
        } else {
            find(labels, count, b)
        };
        if let (Some(from), Some(to)) = (from, to) {
            return Some(if from <= to {
                Ok((from, to))
            } else {
                Err(format!("“{part}” runs backwards"))
            });
        }
    }
    None
}

const EDGE_BAND: f32 = 0.12;

/// The numbers printed alone at the head or foot of a page — its page number, most likely —
/// from its words as (text, how far down the page their middle sits, 0 to 1).
pub fn numbers_at_edges<'a>(words: impl IntoIterator<Item = (&'a str, f32)>) -> Vec<i64> {
    let mut out = Vec::new();
    for (text, down) in words {
        if down > EDGE_BAND && down < 1.0 - EDGE_BAND {
            continue;
        }
        let bare = text.trim_matches(|c: char| "-–—[]().|·•*".contains(c));
        if (1..=4).contains(&bare.len()) && bare.bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(n) = bare.parse::<i64>() {
                if n >= 1 && !out.contains(&n) {
                    out.push(n);
                }
            }
        }
    }
    out
}

/// How far the numbers printed on some pages run from their place in the file, given the
/// numbers found on each as (file page, numbers): the one difference more pages agree on than
/// any other, so long as at least two do. A year or chapter number in a running head never
/// agrees with itself from page to page, so it drops out.
pub fn guess_offset(samples: &[(u32, Vec<i64>)]) -> Option<i64> {
    let mut votes: Vec<(i64, usize)> = Vec::new();
    for (file, numbers) in samples {
        for n in numbers {
            let offset = n - *file as i64;
            match votes.iter_mut().find(|(o, _)| *o == offset) {
                Some((_, v)) => *v += 1,
                None => votes.push((offset, 1)),
            }
        }
    }
    votes.sort_by_key(|&(_, v)| std::cmp::Reverse(v));
    match votes.as_slice() {
        [(o, v), rest @ ..] if *v >= 2 && rest.first().map_or(true, |(_, w)| w < v) => Some(*o),
        _ => None,
    }
}

/// The offset the numbers printed across a document agree on, strictly enough to number every
/// page by it unasked: two pages at the very least, three once there are three to look at, and
/// two in three of the pages that print any number at their head or foot (footnote numbers
/// climbing a page at a time can line up for a while).
pub fn confident_offset(samples: &[(u32, Vec<i64>)]) -> Option<i64> {
    let offset = guess_offset(samples)?;
    let agree = samples
        .iter()
        .filter(|(file, numbers)| numbers.contains(&(*file as i64 + offset)))
        .count();
    let numbered = samples.iter().filter(|(_, n)| !n.is_empty()).count();
    let needed = samples.len().clamp(2, 3);
    (offset != 0 && agree >= needed && 3 * agree >= 2 * numbered).then_some(offset)
}

/// Labels that number file page `p` as `p + offset`; pages before the one numbered 1 are front
/// matter, i, ii, iii, as with numbering a reader sets.
pub fn from_offset(offset: i64, count: u16) -> Vec<Option<String>> {
    (1..=count as u32)
        .map(|file| {
            let n = file as i64 + offset;
            Some(if n >= 1 { n.to_string() } else { roman(file) })
        })
        .collect()
}

/// How many pages are read for their printed numbers, spread through the document.
const PRINTED_SAMPLES: u16 = 40;

/// Page labels read off the numbers printed on the pages, for a PDF that declares none.
pub fn read_printed(doc: &pdfium_render::prelude::PdfDocument<'_>) -> Option<Vec<Option<String>>> {
    let count = doc.pages().len();
    let step = count.div_ceil(PRINTED_SAMPLES).max(1);
    let samples: Vec<(u32, Vec<i64>)> = (0..count)
        .step_by(step as usize)
        .filter_map(|index| {
            let raw = crate::reflow::extract::extract_page(doc, index)?;
            let height = raw.height.max(1.0);
            let found = numbers_at_edges(
                raw.words
                    .iter()
                    .map(|w| (w.text.as_str(), w.centre_y() / height)),
            );
            Some((index as u32 + 1, found))
        })
        .collect();
    confident_offset(&samples).map(|offset| from_offset(offset, count))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> Vec<Option<String>> {
        ["i", "ii", "iii", "1", "2", "3", "4", "A-1"]
            .iter()
            .map(|s| Some(s.to_string()))
            .collect()
    }

    #[test]
    fn an_offprint_is_numbered_from_the_pages_when_they_agree() {
        let article: Vec<(u32, Vec<i64>)> = vec![
            (1, vec![]),
            (2, vec![348]),
            (3, vec![349, 2019]),
            (4, vec![350]),
        ];
        assert_eq!(confident_offset(&article), Some(346));
        let labels = from_offset(346, 4);
        assert_eq!(label(&labels, 1), "347");
        assert_eq!(label(&labels, 4), "350");
    }

    #[test]
    fn numbers_that_merely_match_the_file_or_barely_agree_change_nothing() {
        let same: Vec<(u32, Vec<i64>)> = (1..=5).map(|p| (p, vec![p as i64])).collect();
        assert_eq!(confident_offset(&same), None);
        let footnotes: Vec<(u32, Vec<i64>)> = vec![
            (1, vec![1, 2]),
            (2, vec![3]),
            (3, vec![4, 5]),
            (4, vec![6]),
            (5, vec![12]),
        ];
        assert_eq!(confident_offset(&footnotes), None);
        let two_of_six: Vec<(u32, Vec<i64>)> = vec![
            (1, vec![11]),
            (2, vec![12]),
            (3, vec![7]),
            (4, vec![40]),
            (5, vec![2]),
            (6, vec![90]),
        ];
        assert_eq!(confident_offset(&two_of_six), None);
    }

    #[test]
    fn pages_before_the_first_number_are_front_matter() {
        let labels = from_offset(-2, 5);
        assert_eq!(label(&labels, 1), "i");
        assert_eq!(label(&labels, 2), "ii");
        assert_eq!(label(&labels, 3), "1");
    }

    #[test]
    fn roman_numerals() {
        assert_eq!(roman(1), "i");
        assert_eq!(roman(4), "iv");
        assert_eq!(roman(9), "ix");
        assert_eq!(roman(14), "xiv");
        assert_eq!(roman(40), "xl");
        assert_eq!(roman(1999), "mcmxcix");
    }

    #[test]
    fn own_numbering_gives_front_matter_roman_numerals() {
        let ov = fond_annot::PageLabelOverride {
            start_page: 4,
            start_label: 1,
        };
        let labels: Vec<String> = from_override(&ov, 6).into_iter().flatten().collect();
        assert_eq!(labels, ["i", "ii", "iii", "1", "2", "3"]);
    }

    #[test]
    fn own_numbering_wins_over_the_documents() {
        let ov = fond_annot::PageLabelOverride {
            start_page: 1,
            start_label: 10,
        };
        let native = vec![Some("1".to_string()), Some("2".to_string())];
        assert_eq!(resolve(&native, Some(ov), 2)[0].as_deref(), Some("10"));
        assert_eq!(resolve(&native, None, 2), native);
        assert_eq!(resolve(&[None, None], None, 2), vec![None, None]);
    }

    #[test]
    fn names_show_the_file_page_only_when_it_differs() {
        assert_eq!(name(&book(), 2), "ii (2)");
        assert_eq!(name(&book(), 4), "1 (4)");
        assert_eq!(name(&[], 9), "9");
        assert_eq!(name(&[Some("1".into())], 1), "1");
    }

    #[test]
    fn typing_finds_printed_pages_and_file_pages_in_brackets() {
        let b = book();
        assert_eq!(find(&b, 8, "2"), Some(5));
        assert_eq!(find(&b, 8, "(2)"), Some(2));
        assert_eq!(find(&b, 8, "#2"), Some(2));
        assert_eq!(find(&b, 8, "II"), Some(2));
        assert_eq!(find(&b, 8, "(9)"), None);
        assert_eq!(find(&[], 8, "7"), Some(7));
        assert_eq!(find(&[], 8, "9"), None);
    }

    #[test]
    fn ranges_are_read_as_printed() {
        let b = book();
        assert_eq!(parse_ranges("1-3", &b, 8), Ok(vec![4, 5, 6]));
        assert_eq!(parse_ranges("ii-1", &b, 8), Ok(vec![2, 3, 4]));
        assert_eq!(parse_ranges("(1), 3-", &b, 8), Ok(vec![1, 6, 7, 8]));
        assert_eq!(parse_ranges("-ii", &b, 8), Ok(vec![1, 2]));
        assert_eq!(parse_ranges("A-1", &b, 8), Ok(vec![8]));
        assert_eq!(parse_ranges("1–2", &b, 8), Ok(vec![4, 5]));
    }

    #[test]
    fn range_errors_say_what_is_wrong() {
        let b = book();
        assert_eq!(
            parse_ranges("1-99", &b, 8),
            Err("No page “99” in this document".to_string())
        );
        assert_eq!(
            parse_ranges("3-1", &b, 8),
            Err("“3-1” runs backwards".to_string())
        );
        assert!(parse_ranges("  ", &b, 8).is_err());
    }

    #[test]
    fn without_printed_numbers_ranges_are_file_pages() {
        assert_eq!(parse_ranges("1-3, 8, 2", &[], 10), Ok(vec![1, 2, 3, 8]));
        assert_eq!(parse_ranges("8-", &[], 10), Ok(vec![8, 9, 10]));
        assert!(parse_ranges("0", &[], 10).is_err());
    }

    #[test]
    fn numbering_set_mid_book_counts_back_to_page_one() {
        let ov = fond_annot::PageLabelOverride {
            start_page: 45,
            start_label: 37,
        };
        let labels = from_override(&ov, 50);
        assert_eq!(label(&labels, 9), "1");
        assert_eq!(label(&labels, 8), "viii");
        assert_eq!(label(&labels, 45), "37");
        assert_eq!(first_numbered(&ov), Some(9));
        let late = fond_annot::PageLabelOverride {
            start_page: 2,
            start_label: 10,
        };
        assert_eq!(label(&from_override(&late, 3), 1), "9");
        assert_eq!(first_numbered(&late), None);
    }

    #[test]
    fn a_number_alone_at_the_head_or_foot_is_found() {
        let words = [
            ("Chapter", 0.04),
            ("12", 0.05),
            ("1987", 0.5),
            ("—", 0.95),
            ("37", 0.96),
            ("—", 0.96),
            ("[38]", 0.97),
            ("12345", 0.97),
        ];
        assert_eq!(numbers_at_edges(words), vec![12, 37, 38]);
    }

    #[test]
    fn the_offset_most_pages_agree_on_wins() {
        let samples = vec![
            (44, vec![36, 3]),
            (45, vec![37, 3]),
            (46, vec![38]),
            (47, vec![]),
        ];
        assert_eq!(guess_offset(&samples), Some(-8));
        assert_eq!(guess_offset(&[(10, vec![2])]), None);
        assert_eq!(guess_offset(&[(1, vec![5]), (2, vec![9])]), None);
    }
}
