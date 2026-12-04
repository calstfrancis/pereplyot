//! One printed sheet, drawn the same way for the printer and for the print dialog's preview: a
//! page of the PDF fitted inside the margins with the reader's marks over it, or a page of
//! selected text set in the chosen face.

use gtk4::{cairo, pango};

use crate::print::{Fit, Look, MarkStyle, PageMark};

pub(crate) const PT_PER_MM: f64 = 72.0 / 25.4;

pub(crate) struct LineBox {
    top: f64,
    height: f64,
    baseline: f64,
}

pub(crate) struct Typeset {
    layout: pango::Layout,
    lines: Vec<LineBox>,
    pub pages: Vec<std::ops::Range<usize>>,
}

/// Set `text` in `layout` and break it into sheets of `area` (points).
pub(crate) fn typeset(layout: pango::Layout, text: &str, look: &Look, area: (f64, f64)) -> Typeset {
    let scale = pango::SCALE as f64;
    layout.set_font_description(Some(&pango::FontDescription::from_string(&format!(
        "{} {}",
        look.face.pango(),
        look.size
    ))));
    layout.set_width((area.0 * scale) as i32);
    layout.set_wrap(pango::WrapMode::WordChar);
    layout.set_justify(look.justify);
    layout.set_spacing(((look.line_spacing - 1.0) * look.size * scale) as i32);
    layout.set_text(text);

    let mut lines = Vec::new();
    let mut iter = layout.iter();
    loop {
        let (_, logical) = iter.line_extents();
        lines.push(LineBox {
            top: logical.y() as f64 / scale,
            height: logical.height() as f64 / scale,
            baseline: iter.baseline() as f64 / scale,
        });
        if !iter.next_line() {
            break;
        }
    }

    let mut pages = Vec::new();
    let mut start = 0;
    for i in 0..lines.len() {
        if i > start && lines[i].top + lines[i].height - lines[start].top > area.1 {
            pages.push(start..i);
            start = i;
        }
    }
    pages.push(start..lines.len());
    Typeset {
        layout,
        lines,
        pages,
    }
}

fn small_layout(
    layout: pango::Layout,
    text: &str,
    size: f64,
    width: f64,
    align: pango::Alignment,
) -> pango::Layout {
    layout.set_font_description(Some(&pango::FontDescription::from_string(&format!(
        "Sans {size}"
    ))));
    layout.set_width((width * pango::SCALE as f64) as i32);
    layout.set_alignment(align);
    layout.set_ellipsize(pango::EllipsizeMode::End);
    layout.set_text(text);
    layout
}

#[derive(Clone, Copy)]
pub(crate) struct Frame {
    margin: f64,
    header: f64,
    footer: f64,
}

impl Frame {
    pub fn of(look: &Look) -> Frame {
        let band = look.size.min(11.0) * 2.2;
        Frame {
            margin: look.margin_mm * PT_PER_MM,
            header: if look.header { band } else { 0.0 },
            footer: if look.page_numbers || look.cite {
                band
            } else {
                0.0
            },
        }
    }

    pub fn body(&self, page: (f64, f64)) -> (f64, f64) {
        (
            (page.0 - 2.0 * self.margin).max(36.0),
            (page.1 - 2.0 * self.margin - self.header - self.footer).max(36.0),
        )
    }
}

/// Sheet `page_nr` of typeset text on a printable area of `size` points.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_text_sheet(
    cr: &cairo::Context,
    layouts: &dyn Fn() -> pango::Layout,
    size: (f64, f64),
    set: &Typeset,
    page_nr: usize,
    title: &str,
    locator: Option<&str>,
    look: &Look,
) {
    let Some(range) = set.pages.get(page_nr) else {
        return;
    };
    let frame = Frame::of(look);
    let (w, h) = size;
    let band = look.size.min(11.0) * 0.8;
    let inner = w - 2.0 * frame.margin;
    cr.set_source_rgb(0.0, 0.0, 0.0);
    let first_top = set.lines[range.start].top;
    for i in range.clone() {
        let line = &set.lines[i];
        if let Some(l) = set.layout.line_readonly(i as i32) {
            cr.move_to(
                frame.margin,
                frame.margin + frame.header + line.baseline - first_top,
            );
            pangocairo::functions::show_layout_line(cr, &l);
        }
    }
    cr.set_source_rgb(0.4, 0.4, 0.4);
    if look.header {
        let head = small_layout(layouts(), title, band, inner, pango::Alignment::Left);
        cr.move_to(frame.margin, frame.margin);
        pangocairo::functions::show_layout(cr, &head);
        cr.set_line_width(0.5);
        let y = frame.margin + frame.header - band * 0.6;
        cr.move_to(frame.margin, y);
        cr.line_to(w - frame.margin, y);
        let _ = cr.stroke();
    }
    let foot_y = h - frame.margin - frame.footer + band * 0.6;
    if look.cite {
        if let Some(locator) = locator {
            let cite = small_layout(
                layouts(),
                &format!("{title}, {locator}"),
                band,
                inner * 0.75,
                pango::Alignment::Left,
            );
            cr.move_to(frame.margin, foot_y);
            pangocairo::functions::show_layout(cr, &cite);
        }
    }
    if look.page_numbers {
        let number = small_layout(
            layouts(),
            &format!("{} / {}", page_nr + 1, set.pages.len()),
            band,
            inner,
            pango::Alignment::Right,
        );
        cr.move_to(frame.margin, foot_y);
        pangocairo::functions::show_layout(cr, &number);
    }
}

/// Clean up a rendered page (RGBA, `width` pixels wide) the way `look` asks: picked colours taken
/// out, dark scanner edges cleared, then the paper lightened toward white. Says what the colours
/// took, when there were any.
pub(crate) fn prepare_pixels(
    rgba: &mut [u8],
    width: usize,
    look: &Look,
) -> Option<crate::print_colours::Removed> {
    let removed = look
        .recolour
        .active()
        .then(|| crate::print_colours::remove(rgba, width, &look.recolour));
    let strength = look.lighten_strength();
    if strength > 0.0 {
        let paper = crate::print_pages::paper_level(rgba);
        if look.clear_edges {
            crate::print_pages::clear_edges(rgba, width, paper);
        }
        crate::print_pages::lighten(rgba, paper, strength);
    }
    removed
}

/// A cairo surface holding an RGBA page, for drawing onto a sheet.
pub(crate) fn page_surface(mut rgba: Vec<u8>, w: u32, h: u32) -> Option<cairo::ImageSurface> {
    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    cairo::ImageSurface::create_for_data(
        rgba,
        cairo::Format::ARgb32,
        w as i32,
        h as i32,
        w as i32 * 4,
    )
    .ok()
}

/// Where a page `page_pt` points in size sits on a printable area of `size` points: its top left
/// corner and its scale.
fn placement(size: (f64, f64), (pt_w, pt_h): (f64, f64), look: &Look) -> (f64, f64, f64) {
    let margin = look.margin_mm * PT_PER_MM;
    let (aw, ah) = (
        (size.0 - 2.0 * margin).max(36.0),
        (size.1 - 2.0 * margin).max(36.0),
    );
    let fit = match look.fit {
        Fit::Page => (aw / pt_w).min(ah / pt_h),
        Fit::Actual => 1.0,
    };
    (
        margin + (aw - pt_w * fit) / 2.0,
        margin + (ah - pt_h * fit) / 2.0,
        fit,
    )
}

/// The point of the page under `at` (points on the printable area), as fractions of the page;
/// `None` off the page.
pub(crate) fn page_at(
    size: (f64, f64),
    page_pt: (f64, f64),
    look: &Look,
    at: (f64, f64),
) -> Option<(f64, f64)> {
    let (x, y, fit) = placement(size, page_pt, look);
    let fx = (at.0 - x) / (page_pt.0 * fit);
    let fy = (at.1 - y) / (page_pt.1 * fit);
    ((0.0..=1.0).contains(&fx) && (0.0..=1.0).contains(&fy)).then_some((fx, fy))
}

/// A page of the PDF, `page_pt` points in size, fitted on a printable area of `size` points,
/// with the reader's marks over it and the page's name small at the foot.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_page_sheet(
    cr: &cairo::Context,
    layouts: &dyn Fn() -> pango::Layout,
    size: (f64, f64),
    page: &cairo::ImageSurface,
    page_pt: (f64, f64),
    look: &Look,
    marks: &[&PageMark],
    stamp: Option<&str>,
) {
    let (pt_w, pt_h) = page_pt;
    let (x, y, fit) = placement(size, page_pt, look);
    let _ = cr.save();
    cr.translate(x, y);
    cr.scale(fit, fit);
    let _ = cr.save();
    cr.scale(pt_w / page.width() as f64, pt_h / page.height() as f64);
    let _ = cr.set_source_surface(page, 0.0, 0.0);
    cr.source().set_filter(cairo::Filter::Good);
    let _ = cr.paint();
    let _ = cr.restore();
    draw_marks(cr, page_pt, marks);
    let _ = cr.restore();
    if let Some(stamp) = stamp {
        let edge = 14.0;
        let tag = small_layout(
            layouts(),
            stamp,
            8.0,
            size.0 - 2.0 * edge,
            pango::Alignment::Right,
        );
        cr.set_source_rgb(0.35, 0.35, 0.35);
        cr.move_to(edge, size.1 - edge - 10.0);
        pangocairo::functions::show_layout(cr, &tag);
    }
}

/// Marks over a page drawn in its own points: a highlight multiplies like ink from a marker pen,
/// so the words under it stay as dark as they were.
fn draw_marks(cr: &cairo::Context, (pw, ph): (f64, f64), marks: &[&PageMark]) {
    for mark in marks {
        let [r, g, b] = mark.rgb.map(|c| c as f64 / 255.0);
        for &[x0, y0, x1, y1] in &mark.rects {
            let (x0, y0, x1, y1) = (x0 * pw, y0 * ph, x1 * pw, y1 * ph);
            let (w, h) = (x1 - x0, y1 - y0);
            match mark.style {
                MarkStyle::Highlight => {
                    cr.set_operator(cairo::Operator::Multiply);
                    cr.set_source_rgba(r, g, b, 0.6);
                    cr.rectangle(x0, y0, w, h);
                    let _ = cr.fill();
                    cr.set_operator(cairo::Operator::Over);
                }
                MarkStyle::Underline => {
                    cr.set_source_rgba(r, g, b, 0.95);
                    cr.rectangle(x0, y1 - h * 0.12, w, (h * 0.12).max(0.8));
                    let _ = cr.fill();
                }
                MarkStyle::Strikeout => {
                    cr.set_source_rgba(r, g, b, 0.95);
                    cr.rectangle(x0, y0 + h * 0.46, w, (h * 0.08).max(0.8));
                    let _ = cr.fill();
                }
                MarkStyle::Outline => {
                    cr.set_source_rgba(r, g, b, 0.95);
                    cr.set_line_width(1.2);
                    cr.set_dash(&[4.0, 2.0], 0.0);
                    cr.rectangle(x0, y0, w, h);
                    let _ = cr.stroke();
                    cr.set_dash(&[], 0.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_on_the_sheet_finds_its_place_on_the_page() {
        let look = Look {
            margin_mm: 0.0,
            ..Look::default()
        };
        let size = (200.0, 400.0);
        let page = (100.0, 100.0);
        assert_eq!(page_at(size, page, &look, (100.0, 200.0)), Some((0.5, 0.5)));
        assert_eq!(page_at(size, page, &look, (0.0, 100.0)), Some((0.0, 0.0)));
        assert_eq!(page_at(size, page, &look, (100.0, 50.0)), None);
    }
}
