//! What a page print job says about its pages, and the clean-up it can apply to a scan.

/// A page named the way the document counts it, then as the file counts it from 1: "iv (4)".
/// A document that numbers its pages as the file does is just "4".
pub fn page_name(labels: &[Option<String>], page: u32) -> String {
    let file = page.to_string();
    match labels
        .get(page.wrapping_sub(1) as usize)
        .and_then(|l| l.as_deref())
    {
        Some(label) if !label.is_empty() && label != file => format!("{label} ({file})"),
        _ => file,
    }
}

/// The pages a job will print, for the dialog to say before anything is printed. The print
/// dialog and its preview count the job's own sheets from 1, so that is said too.
pub fn summarize(labels: &[Option<String>], pages: &[u32]) -> String {
    let name = |p: u32| page_name(labels, p);
    let n = pages.len();
    let contiguous = n > 1 && pages.windows(2).all(|w| w[1] == w[0] + 1);
    let list = if n == 0 {
        return "No pages".to_string();
    } else if n == 1 {
        name(pages[0])
    } else if contiguous {
        format!("{} to {}", name(pages[0]), name(pages[n - 1]))
    } else if n <= 6 {
        pages
            .iter()
            .map(|&p| name(p))
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        let head: Vec<String> = pages[..3].iter().map(|&p| name(p)).collect();
        format!("{} … {}", head.join(", "), name(pages[n - 1]))
    };
    match n {
        1 => format!("Page {list}"),
        _ => format!(
            "Pages {list} · {n} pages. In the print dialog and its preview they are pages 1 to {n}."
        ),
    }
}

const PAPER_PERCENTILE: f64 = 0.9;
const PAPER_FLOOR: f64 = 110.0;

/// The tone of the paper in an RGBA page: the level most of the page is brighter than, per
/// channel, so a tinted or grey scan reports its tint.
pub fn paper_level(rgba: &[u8]) -> [f64; 3] {
    let mut hist = [[0u32; 256]; 3];
    for px in rgba.chunks_exact(4) {
        for c in 0..3 {
            hist[c][px[c] as usize] += 1;
        }
    }
    let total: u32 = hist[0].iter().sum();
    let mut out = [255.0; 3];
    if total == 0 {
        return out;
    }
    let want = (total as f64 * (1.0 - PAPER_PERCENTILE)) as u32;
    for c in 0..3 {
        let mut above = 0u32;
        for level in (0..256).rev() {
            above += hist[c][level];
            if above > want {
                out[c] = (level as f64).max(PAPER_FLOOR);
                break;
            }
        }
    }
    out
}

/// Move the paper tone of an RGBA page toward white, and the darkest ink slightly darker, by
/// `strength` 0 to 1. Layout and ink are left where they are; only the levels change.
pub fn lighten(rgba: &mut [u8], paper: [f64; 3], strength: f64) {
    let s = strength.clamp(0.0, 1.0);
    if s <= 0.0 {
        return;
    }
    let mut table = [[0u8; 256]; 3];
    for c in 0..3 {
        let white = 255.0 + (paper[c] - 255.0) * s;
        let black = paper[c] * 0.16 * s;
        let span = (white - black).max(1.0);
        for (v, out) in table[c].iter_mut().enumerate() {
            *out = ((v as f64 - black) * 255.0 / span)
                .clamp(0.0, 255.0)
                .round() as u8;
        }
    }
    for px in rgba.chunks_exact_mut(4) {
        for c in 0..3 {
            px[c] = table[c][px[c] as usize];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels() -> Vec<Option<String>> {
        vec![
            Some("i".into()),
            Some("ii".into()),
            Some("1".into()),
            Some("2".into()),
            None,
        ]
    }

    #[test]
    fn a_page_is_named_both_ways_when_the_numbers_differ() {
        assert_eq!(page_name(&labels(), 2), "ii (2)");
        assert_eq!(page_name(&labels(), 3), "1 (3)");
    }

    #[test]
    fn a_page_numbered_as_the_file_is_named_once() {
        assert_eq!(page_name(&[Some("1".into())], 1), "1");
        assert_eq!(page_name(&labels(), 5), "5");
        assert_eq!(page_name(&[], 9), "9");
    }

    #[test]
    fn a_run_of_pages_is_named_by_its_ends() {
        assert_eq!(
            summarize(&labels(), &[3, 4]),
            "Pages 1 (3) to 2 (4) · 2 pages. In the print dialog and its preview they are pages 1 to 2."
        );
        assert_eq!(summarize(&labels(), &[3]), "Page 1 (3)");
    }

    #[test]
    fn a_scattered_list_is_shortened() {
        let s = summarize(&[], &[1, 3, 5, 7, 9, 11, 13]);
        assert!(s.starts_with("Pages 1, 3, 5 … 13 · 7 pages"));
        assert_eq!(
            summarize(&[], &[2, 4]).split(" · ").next(),
            Some("Pages 2, 4")
        );
    }

    #[test]
    fn paper_is_what_most_of_the_page_is() {
        let mut page = Vec::new();
        for i in 0..1000 {
            let v = if i % 10 == 0 { 20 } else { 170 };
            page.extend_from_slice(&[v, v, v, 255]);
        }
        let p = paper_level(&page);
        assert!(p.iter().all(|&c| (c - 170.0).abs() < 1.0));
    }

    #[test]
    fn lightening_turns_the_paper_white_and_keeps_the_ink() {
        let mut px = [170, 160, 140, 255, 10, 10, 10, 255];
        lighten(&mut px, [170.0, 160.0, 140.0], 1.0);
        assert_eq!(&px[..3], &[255, 255, 255]);
        assert!(px[4] < 5);
        assert_eq!(px[3], 255);
    }

    #[test]
    fn no_strength_changes_nothing_and_white_paper_stays_put() {
        let mut px = [200, 100, 50, 255];
        lighten(&mut px, [170.0, 170.0, 170.0], 0.0);
        assert_eq!(px, [200, 100, 50, 255]);
        let mut white = [255, 255, 255, 255, 0, 0, 0, 255];
        lighten(&mut white, [255.0; 3], 0.5);
        assert_eq!(white, [255, 255, 255, 255, 0, 0, 0, 255]);
    }
}
