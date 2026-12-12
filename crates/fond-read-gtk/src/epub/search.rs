use super::*;

/// Return this reader's per-chapter plain-text search index, building and caching it on
/// first use by reading each `spine` chapter straight from `cache_dir` (already extracted
/// when the reader opened) and stripping tags via `fond_doc::strip_epub_tags` — the same
/// tag-stripping `fond_doc::extract_epub_text` uses for the library-wide search index, just
/// kept per-chapter here instead of joined into one string, so a match can be attributed to
/// a chapter to jump to.
pub(super) fn epub_chapter_texts(state: &Rc<RefCell<EpubReaderState>>) -> Vec<String> {
    if let Some(texts) = &state.borrow().chapter_texts {
        return texts.clone();
    }
    let (cache_dir, spine) = {
        let r = state.borrow();
        (r.cache_dir.clone(), r.spine.clone())
    };
    let texts: Vec<String> = spine
        .iter()
        .map(|chapter| {
            std::fs::read_to_string(cache_dir.join(chapter))
                .map(|xml| fond_doc::strip_epub_tags(&xml))
                .unwrap_or_default()
        })
        .collect();
    state.borrow_mut().chapter_texts = Some(texts.clone());
    texts
}

/// One whole-book search hit: which chapter (`spine` index) it's in, and a short excerpt of
/// surrounding context with the match itself in the returned range (`match_start`/`match_end`,
/// byte offsets into `snippet`) so the results list can bold it.
pub(super) struct EpubWholeBookMatch {
    pub(super) chapter: usize,
    pub(super) snippet: String,
    pub(super) match_start: usize,
    pub(super) match_end: usize,
}

/// Search every chapter's plain-text index for `query` (case-insensitive substring), capped
/// at `EPUB_WHOLE_BOOK_MATCH_LIMIT` total hits so a common word in a long book doesn't build
/// an unbounded results list. Each hit carries ~50 characters of context on each side of the
/// match, trimmed to whitespace boundaries where possible so excerpts don't start/end mid-word.
pub(super) const EPUB_WHOLE_BOOK_MATCH_LIMIT: usize = 200;

pub(super) fn epub_search_whole_book(
    state: &Rc<RefCell<EpubReaderState>>,
    query: &str,
) -> Vec<EpubWholeBookMatch> {
    if query.trim().is_empty() {
        return Vec::new();
    }
    let texts = epub_chapter_texts(state);
    let mut results = Vec::new();
    'chapters: for (chapter, text) in texts.iter().enumerate() {
        for (idx, end) in find_case_insensitive(text, query) {
            let ctx_start = text[..idx]
                .char_indices()
                .rev()
                .take(50)
                .last()
                .map(|(i, _)| i)
                .unwrap_or(0);
            let ctx_end = text[end..]
                .char_indices()
                .nth(50)
                .map(|(i, _)| end + i)
                .unwrap_or(text.len());
            results.push(EpubWholeBookMatch {
                chapter,
                snippet: text[ctx_start..ctx_end].to_string(),
                match_start: idx - ctx_start,
                match_end: end - ctx_start,
            });
            if results.len() >= EPUB_WHOLE_BOOK_MATCH_LIMIT {
                break 'chapters;
            }
        }
    }
    results
}

/// Every case-insensitive match of `query` in `text`, as byte ranges into `text` itself.
/// Lowercasing can change a character's length ("İ" is two bytes, its lowercase three), so
/// positions found in the lowercased copy are mapped back to whole characters of the original.
fn find_case_insensitive(text: &str, query: &str) -> Vec<(usize, usize)> {
    let needle = query.to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let mut haystack = String::with_capacity(text.len());
    // For each byte of `haystack`, the original character it came from: (start, end).
    let mut origin: Vec<(usize, usize)> = Vec::with_capacity(text.len());
    for (i, c) in text.char_indices() {
        let span = (i, i + c.len_utf8());
        for l in c.to_lowercase() {
            haystack.push(l);
            origin.extend(std::iter::repeat(span).take(l.len_utf8()));
        }
    }
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(rel) = haystack[from..].find(&needle) {
        let start = from + rel;
        let end = start + needle.len();
        out.push((origin[start].0, origin[end - 1].1));
        from = end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::find_case_insensitive;

    #[test]
    fn matches_map_back_to_the_original_text() {
        for (text, query) in [
            ("İö x", "ö"),
            ("İ şeyş", "ş"),
            ("İİ ğa", "a"),
            ("İstanbul", "i"),
            ("İstanbul", "stan"),
            ("Straße ẞ", "ß"),
            ("Hello WORLD", "world"),
        ] {
            let hits = find_case_insensitive(text, query);
            assert!(!hits.is_empty(), "{text:?} / {query:?}");
            for (s, e) in hits {
                assert!(text.is_char_boundary(s) && text.is_char_boundary(e) && s < e);
            }
        }
        assert_eq!(find_case_insensitive("İstanbul", "stan"), vec![(2, 6)]);
        assert_eq!(find_case_insensitive("a A a", "a").len(), 3);
        assert!(find_case_insensitive("abc", "").is_empty());
    }
}
