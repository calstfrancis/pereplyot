//! Printing: a selection set as text in a face and size of the reader's choosing, or whole pages
//! of a PDF as they are, with the reader's own marks if they like. One dialog asks what to print
//! and how, showing each sheet as it will come out; GTK's own print dialog takes it from there.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use gtk4::{cairo, gdk, glib, pango, prelude::*};
use libadwaita as adw;
use libadwaita::prelude::*;
use serde::{Deserialize, Serialize};

use crate::print_sheet::{
    draw_page_sheet, draw_text_sheet, page_surface, prepare_pixels, typeset, Frame,
};

const PAGE_DPI_SCALE: f64 = 200.0 / 72.0;
/// Pixels per point of the dialog's sheet preview: sharp at twice its size on screen.
const PREVIEW_PX_PER_PT: f64 = 1.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Face {
    #[default]
    Serif,
    Sans,
    Mono,
}

impl Face {
    const ALL: [Face; 3] = [Face::Serif, Face::Sans, Face::Mono];

    fn label(self) -> &'static str {
        match self {
            Face::Serif => "Serif",
            Face::Sans => "Sans",
            Face::Mono => "Monospace",
        }
    }

    pub(crate) fn pango(self) -> &'static str {
        match self {
            Face::Serif => "Serif",
            Face::Sans => "Sans",
            Face::Mono => "Monospace",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Fit {
    #[default]
    Page,
    Actual,
}

/// How a print job looks. Remembered between jobs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub face: Face,
    pub size: f64,
    pub line_spacing: f64,
    pub margin_mm: f64,
    pub justify: bool,
    pub header: bool,
    pub page_numbers: bool,
    pub cite: bool,
    pub fit: Fit,
    /// Whether to raise the paper tone of scanned pages toward white. `None` in settings saved
    /// before it was a switch of its own, where a non-zero `lighten` meant on.
    #[serde(default)]
    pub lighten_on: Option<bool>,
    /// 0 to 1: how far.
    pub lighten: f64,
    /// While lightening, turn the scanner's dark edges and spine shadow into paper too.
    pub clear_edges: bool,
    pub stamp: bool,
    /// Print the reader's highlights and other marks over the pages.
    pub marks: bool,
    /// Colours taken out of the pages; kept per document, not with the rest.
    #[serde(skip)]
    pub(crate) recolour: crate::print_colours::Recolour,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            face: Face::Serif,
            size: 12.0,
            line_spacing: 1.3,
            margin_mm: 22.0,
            justify: false,
            header: true,
            page_numbers: true,
            cite: true,
            fit: Fit::Page,
            lighten_on: Some(false),
            lighten: LIGHTEN_DEFAULT,
            clear_edges: true,
            stamp: false,
            marks: true,
            recolour: crate::print_colours::Recolour::default(),
        }
    }
}

const SIZE_RANGE: (f64, f64) = (6.0, 36.0);
const SPACING_RANGE: (f64, f64) = (1.0, 2.5);
const MARGIN_RANGE: (f64, f64) = (0.0, 60.0);

impl Look {
    fn clamped(mut self) -> Look {
        self.size = self.size.clamp(SIZE_RANGE.0, SIZE_RANGE.1);
        self.line_spacing = self.line_spacing.clamp(SPACING_RANGE.0, SPACING_RANGE.1);
        self.margin_mm = self.margin_mm.clamp(MARGIN_RANGE.0, MARGIN_RANGE.1);
        if self.lighten_on.is_none() {
            self.lighten_on = Some(self.lighten > 0.0);
        }
        self.lighten = if self.lighten > 0.0 {
            self.lighten.clamp(0.05, 1.0)
        } else {
            LIGHTEN_DEFAULT
        };
        self.recolour = self.recolour.clamped();
        self
    }

    /// How far to lighten, 0 when it is off.
    pub(crate) fn lighten_strength(&self) -> f64 {
        if self.lighten_on == Some(true) {
            self.lighten
        } else {
            0.0
        }
    }

    fn path() -> PathBuf {
        glib::user_config_dir().join("pereplyot").join("print.json")
    }

    pub fn load() -> Look {
        use crate::fsutil::{lenient, load_checked, Loaded};
        match load_checked(&Look::path(), lenient::<Look>) {
            Loaded::Ok(l) => l,
            Loaded::Missing => Look::default(),
            Loaded::Corrupt {
                recovered_from_backup,
                ..
            } => recovered_from_backup.unwrap_or_default(),
        }
        .clamped()
    }

    fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = crate::fsutil::write_atomic(&Look::path(), json.as_bytes());
        }
    }
}

/// Text picked out of the document.
#[derive(Clone)]
pub struct Selection {
    pub text: String,
    /// Where it comes from ("42", "chapter 3"), for the footer.
    pub locator: Option<String>,
}

/// A PDF whose pages can be printed as they are.
#[derive(Clone)]
pub struct Pages {
    pub path: PathBuf,
    /// 1-based.
    pub current: u32,
    pub count: u32,
    /// The document's own page numbers, by 0-based page; empty where it has none.
    pub labels: Vec<Option<String>>,
    /// The Contents sections the current page is in, outermost first.
    pub sections: Vec<Section>,
    /// The reader's marks, for printing over the pages.
    pub marks: Vec<PageMark>,
}

/// A part of the document from its Contents, with the file pages it runs over (1-based).
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub title: String,
    pub first: u32,
    pub last: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkStyle {
    Highlight,
    Underline,
    Strikeout,
    /// A clipped area: outlined, with the page showing through.
    Outline,
}

/// One of the reader's marks on a page, for printing.
#[derive(Clone, Debug, PartialEq)]
pub struct PageMark {
    /// 1-based.
    pub page: u32,
    pub style: MarkStyle,
    pub rgb: [u8; 3],
    /// `[x0, y0, x1, y1]` as fractions of the page as shown, from its top left.
    pub rects: Vec<[f64; 4]>,
}

/// A page rendered once for the preview; the dialog's settings are applied to a copy each time.
struct PageImage {
    page: u32,
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    pt: (f64, f64),
    paper: [f64; 3],
}

pub type ChapterPrint = Rc<dyn Fn(&gtk4::Window)>;

pub struct Request {
    pub title: String,
    pub selection: Option<Selection>,
    pub pages: Option<Pages>,
    /// Prints what the reader shows by its own means (an EPUB chapter, through the web view),
    /// leaving the look to it.
    pub chapter: Option<ChapterPrint>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Scope {
    Selection,
    Current,
    /// Index into `Pages::sections`.
    Section(usize),
    Range,
    All,
    Chapter,
}

const SECTION_TITLE_CHARS: usize = 34;

impl Scope {
    fn label(self, pages: Option<&Pages>) -> String {
        match self {
            Scope::Selection => "Selected text".to_string(),
            Scope::Current => "This page".to_string(),
            Scope::Section(i) => {
                let title = pages
                    .and_then(|p| p.sections.get(i))
                    .map(|s| s.title.as_str())
                    .unwrap_or("");
                let short: String = title.chars().take(SECTION_TITLE_CHARS).collect();
                let more = if title.chars().count() > SECTION_TITLE_CHARS {
                    "…"
                } else {
                    ""
                };
                format!("Section: {short}{more}")
            }
            Scope::Range => "Pages…".to_string(),
            Scope::All => "Whole document".to_string(),
            Scope::Chapter => "This chapter".to_string(),
        }
    }

    fn prints_pages(self) -> bool {
        matches!(
            self,
            Scope::Current | Scope::Section(_) | Scope::Range | Scope::All
        )
    }
}

/// The file pages `scope` prints, or what is wrong with the range typed for it.
fn pages_for(scope: Scope, pages: &Pages, range: &str) -> Result<Vec<u32>, String> {
    match scope {
        Scope::Current => Ok(vec![pages.current]),
        Scope::Section(i) => pages
            .sections
            .get(i)
            .map(|s| (s.first..=s.last).collect())
            .ok_or_else(|| "No such section".to_string()),
        Scope::Range => crate::page_numbers::parse_ranges(range, &pages.labels, pages.count),
        Scope::All => Ok((1..=pages.count).collect()),
        _ => Ok(Vec::new()),
    }
}

/// Selected text as paragraphs: the line breaks a page imposes are not the reader's to keep,
/// and a word split across lines by a hyphen is joined.
pub fn unwrap_lines(text: &str) -> String {
    let mut paragraphs: Vec<String> = Vec::new();
    let mut current = String::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() {
            if !current.is_empty() {
                paragraphs.push(std::mem::take(&mut current));
            }
            continue;
        }
        if current.is_empty() {
            current.push_str(line);
        } else if current.ends_with('-')
            && current
                .chars()
                .rev()
                .nth(1)
                .is_some_and(|c| c.is_alphabetic())
            && line.chars().next().is_some_and(|c| c.is_lowercase())
        {
            current.pop();
            current.push_str(line);
        } else {
            current.push(' ');
            current.push_str(line);
        }
    }
    if !current.is_empty() {
        paragraphs.push(current);
    }
    paragraphs.join("\n\n")
}

fn run_text_job(
    parent: &gtk4::Window,
    action: gtk4::PrintOperationAction,
    title: &str,
    selection: &Selection,
    look: &Look,
) {
    let body = unwrap_lines(&selection.text);
    let set: Rc<RefCell<Option<crate::print_sheet::Typeset>>> = Rc::new(RefCell::new(None));
    let op = new_operation(title);
    let look = look.clone();
    {
        let set = set.clone();
        let look = look.clone();
        op.connect_begin_print(move |op, ctx| {
            let area = Frame::of(&look).body((ctx.width(), ctx.height()));
            let typeset = typeset(ctx.create_pango_layout(), &body, &look, area);
            op.set_n_pages(typeset.pages.len() as i32);
            *set.borrow_mut() = Some(typeset);
        });
    }
    let title = title.to_string();
    let locator = selection.locator.clone();
    op.connect_draw_page(move |_, ctx, page_nr| {
        let guard = set.borrow();
        let Some(set) = guard.as_ref() else { return };
        draw_text_sheet(
            &ctx.cairo_context(),
            &|| ctx.create_pango_layout(),
            (ctx.width(), ctx.height()),
            set,
            page_nr as usize,
            &title,
            locator.as_deref(),
            &look,
        );
    });
    launch(op, parent, action);
}

fn run_pages_job(
    parent: &gtk4::Window,
    action: gtk4::PrintOperationAction,
    title: &str,
    source: &Pages,
    pages: Vec<u32>,
    look: &Look,
) {
    let op = new_operation(title);
    op.set_n_pages(pages.len() as i32);
    let path = source.path.clone();
    let labels = source.labels.clone();
    let marks: Vec<PageMark> = if look.marks {
        let wanted: std::collections::HashSet<u32> = pages.iter().copied().collect();
        source
            .marks
            .iter()
            .filter(|m| wanted.contains(&m.page))
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    let look = look.clone();
    op.connect_draw_page(move |_, ctx, page_nr| {
        let Some(&page) = pages.get(page_nr as usize) else {
            return;
        };
        let Some((clip, pt_w, pt_h)) = crate::clip::render_page(&path, page, PAGE_DPI_SCALE) else {
            return;
        };
        let mut rgba = clip.rgba;
        let _ = prepare_pixels(&mut rgba, clip.width as usize, &look);
        let Some(surface) = page_surface(rgba, clip.width, clip.height) else {
            return;
        };
        let on_page: Vec<&PageMark> = marks.iter().filter(|m| m.page == page).collect();
        let stamp = look.stamp.then(|| crate::page_numbers::name(&labels, page));
        draw_page_sheet(
            &ctx.cairo_context(),
            &|| ctx.create_pango_layout(),
            (ctx.width(), ctx.height()),
            &surface,
            (pt_w, pt_h),
            &look,
            &on_page,
            stamp.as_deref(),
        );
    });
    launch(op, parent, action);
}

thread_local! {
    static SETTINGS: RefCell<Option<gtk4::PrintSettings>> = const { RefCell::new(None) };
}

/// A print operation that remembers the printer, paper and copies from the last job, but not
/// which of its pages that job printed: this job's pages are already the ones chosen.
fn new_operation(title: &str) -> gtk4::PrintOperation {
    let op = gtk4::PrintOperation::new();
    op.set_unit(gtk4::Unit::Points);
    op.set_job_name(title);
    op.set_allow_async(true);
    op.set_embed_page_setup(true);
    SETTINGS.with(|s| {
        let settings = s.borrow().as_ref().map(|s| s.copy());
        if let Some(settings) = &settings {
            settings.set_print_pages(gtk4::PrintPages::All);
            settings.set_page_ranges(&[]);
            settings.set_page_set(gtk4::PageSet::All);
        }
        op.set_print_settings(settings.as_ref());
    });
    op
}

fn launch(op: gtk4::PrintOperation, parent: &gtk4::Window, action: gtk4::PrintOperationAction) {
    let weak_parent = parent.downgrade();
    op.connect_done(move |op, result| {
        SETTINGS.with(|s| *s.borrow_mut() = op.print_settings());
        if let (gtk4::PrintOperationResult::Error, Some(parent)) = (result, weak_parent.upgrade()) {
            gtk4::AlertDialog::builder()
                .message("Could not print")
                .detail("The print job failed.")
                .build()
                .show(Some(&parent));
        }
    });
    let _ = op.run(action, Some(parent));
}

/// The paper the next job will most likely use, in points, and the part of it a printer reaches
/// as `[left, top, width, height]`: from the last job's settings, else the locale's default.
fn sheet() -> ((f64, f64), [f64; 4]) {
    let (paper, landscape) = SETTINGS.with(|s| {
        s.borrow().as_ref().map_or((None, false), |s| {
            (
                s.paper_size(),
                matches!(
                    s.orientation(),
                    gtk4::PageOrientation::Landscape | gtk4::PageOrientation::ReverseLandscape
                ),
            )
        })
    });
    let paper = paper.unwrap_or_else(|| gtk4::PaperSize::new(None));
    let u = gtk4::Unit::Points;
    let (mut w, mut h) = (paper.width(u), paper.height(u));
    let (mut top, mut bottom, mut left, mut right) = (
        paper.default_top_margin(u),
        paper.default_bottom_margin(u),
        paper.default_left_margin(u),
        paper.default_right_margin(u),
    );
    if landscape {
        std::mem::swap(&mut w, &mut h);
        (top, bottom, left, right) = (left, right, bottom, top);
    }
    (
        (w, h),
        [
            left,
            top,
            (w - left - right).max(72.0),
            (h - top - bottom).max(72.0),
        ],
    )
}

/// A picture of one sheet, drawn by `draw` on its printable area as the printer would.
fn preview_sheet(
    draw: impl FnOnce(&cairo::Context, &dyn Fn() -> pango::Layout, (f64, f64)),
) -> Option<gdk::Texture> {
    let ((pw, ph), [left, top, aw, ah]) = sheet();
    let (w, h) = (
        (pw * PREVIEW_PX_PER_PT).round() as i32,
        (ph * PREVIEW_PX_PER_PT).round() as i32,
    );
    let mut surface = cairo::ImageSurface::create(cairo::Format::ARgb32, w, h).ok()?;
    {
        let cr = cairo::Context::new(&surface).ok()?;
        cr.set_source_rgb(1.0, 1.0, 1.0);
        cr.paint().ok()?;
        cr.scale(PREVIEW_PX_PER_PT, PREVIEW_PX_PER_PT);
        cr.translate(left, top);
        cr.rectangle(0.0, 0.0, aw, ah);
        cr.clip();
        let fonts = pangocairo::functions::create_context(&cr);
        pangocairo::functions::context_set_resolution(&fonts, 72.0);
        draw(&cr, &|| pango::Layout::new(&fonts), (aw, ah));
    }
    surface.flush();
    let stride = surface.stride() as usize;
    let bytes = glib::Bytes::from(&surface.data().ok()?[..]);
    Some(
        gdk::MemoryTexture::new(
            w,
            h,
            gdk::MemoryFormat::B8g8r8a8Premultiplied,
            &bytes,
            stride,
        )
        .upcast(),
    )
}

const LIGHTEN_DEFAULT: f64 = 1.0;
const LIGHTEN_ABOUT: &str = "For scans that would print grey or dark. Ink and layout stay put.";

/// Ask what to print and how, then print it.
pub fn show(parent: &impl IsA<gtk4::Window>, request: Request) {
    let parent: gtk4::Window = parent.clone().upcast();
    let mut scopes = Vec::new();
    if request.selection.is_some() {
        scopes.push(Scope::Selection);
    }
    if let Some(p) = &request.pages {
        scopes.push(Scope::Current);
        scopes.extend((0..p.sections.len()).map(Scope::Section));
        scopes.extend([Scope::Range, Scope::All]);
    }
    if request.chapter.is_some() {
        scopes.push(Scope::Chapter);
    }
    if scopes.is_empty() {
        return;
    }

    let request = Rc::new(request);
    let look = Rc::new(RefCell::new(Look::load()));
    let has_marks = request.pages.as_ref().is_some_and(|p| !p.marks.is_empty());
    let dialog = adw::Window::new();
    dialog.set_title(Some("Print"));
    dialog.set_modal(true);
    dialog.set_transient_for(Some(&parent));
    dialog.set_default_size(880, 700);

    let page = adw::PreferencesPage::new();
    page.set_hexpand(true);

    let what = adw::PreferencesGroup::new();
    what.set_title("What to print");
    let scope_row = adw::ComboRow::new();
    scope_row.set_title("Print");
    let scope_labels: Vec<String> = scopes
        .iter()
        .map(|s| s.label(request.pages.as_ref()))
        .collect();
    scope_row.set_model(Some(&gtk4::StringList::new(
        &scope_labels.iter().map(String::as_str).collect::<Vec<_>>(),
    )));
    what.add(&scope_row);
    let range_row = adw::EntryRow::new();
    let printed = request
        .pages
        .as_ref()
        .is_some_and(|p| crate::page_numbers::differs(&p.labels));
    range_row.set_title(if printed {
        "Pages, as numbered in the document"
    } else {
        "Pages"
    });
    range_row.set_tooltip_text(Some(if printed {
        "For example 12-30, iv, 45-. Put a file page in brackets: (14)"
    } else {
        "For example 1-5, 8, 11-"
    }));
    if let Some(p) = &request.pages {
        range_row.set_text(&crate::page_numbers::label(&p.labels, p.current));
    }
    what.add(&range_row);
    let summary_row = adw::ActionRow::new();
    summary_row.set_use_markup(false);
    summary_row.set_title_lines(0);
    summary_row.set_subtitle_lines(0);
    let summary_icon = gtk4::Image::from_icon_name("document-print-symbolic");
    summary_row.add_prefix(&summary_icon);
    what.add(&summary_row);
    page.add(&what);

    let text_group = adw::PreferencesGroup::new();
    text_group.set_title("Text");
    let face_row = adw::ComboRow::new();
    face_row.set_title("Typeface");
    face_row.set_model(Some(&gtk4::StringList::new(
        &Face::ALL.iter().map(|f| f.label()).collect::<Vec<_>>(),
    )));
    let size_row = adw::SpinRow::with_range(SIZE_RANGE.0, SIZE_RANGE.1, 0.5);
    size_row.set_title("Size (pt)");
    let spacing_row = adw::SpinRow::with_range(SPACING_RANGE.0, SPACING_RANGE.1, 0.05);
    spacing_row.set_title("Line spacing");
    spacing_row.set_digits(2);
    let justify_row = adw::SwitchRow::new();
    justify_row.set_title("Justify");
    text_group.add(&face_row);
    text_group.add(&size_row);
    text_group.add(&spacing_row);
    text_group.add(&justify_row);
    page.add(&text_group);

    let layout_group = adw::PreferencesGroup::new();
    layout_group.set_title("Page");
    let margin_row = adw::SpinRow::with_range(MARGIN_RANGE.0, MARGIN_RANGE.1, 1.0);
    margin_row.set_title("Margins (mm)");
    layout_group.add(&margin_row);
    let fit_row = adw::ComboRow::new();
    fit_row.set_title("Scale");
    fit_row.set_model(Some(&gtk4::StringList::new(&[
        "Fit to page",
        "Actual size",
    ])));
    layout_group.add(&fit_row);
    let header_row = adw::SwitchRow::new();
    header_row.set_title("Title at the top");
    layout_group.add(&header_row);
    let numbers_row = adw::SwitchRow::new();
    numbers_row.set_title("Page numbers");
    layout_group.add(&numbers_row);
    let cite_row = adw::SwitchRow::new();
    cite_row.set_title("Source and page at the bottom");
    layout_group.add(&cite_row);
    let marks_row = adw::SwitchRow::new();
    marks_row.set_title("Your highlights and marks");
    layout_group.add(&marks_row);
    let stamp_row = adw::SwitchRow::new();
    stamp_row.set_title("Number each sheet");
    stamp_row.set_subtitle(&match request.pages.as_ref() {
        Some(p) if printed => format!(
            "Prints “{}” small at the foot, to match sheets to the document",
            crate::page_numbers::name(&p.labels, p.current)
        ),
        _ => "Prints the page number small at the foot".to_string(),
    });
    layout_group.add(&stamp_row);
    page.add(&layout_group);

    let toasts = adw::ToastOverlay::new();
    let colour_rows = crate::print_colours::ColourRows::new(
        request
            .pages
            .as_ref()
            .map(|p| crate::print_colours::recall(&p.path))
            .unwrap_or_default(),
        &toasts,
    );
    let scan_group = adw::PreferencesGroup::new();
    scan_group.add(&colour_rows.row);
    let lighten_row = adw::ExpanderRow::new();
    lighten_row.set_title("Lighten scanned pages");
    lighten_row.set_subtitle(LIGHTEN_ABOUT);
    lighten_row.set_show_enable_switch(true);
    let strength_row = adw::ActionRow::new();
    strength_row.set_title("Strength");
    let lighten_scale = gtk4::Scale::with_range(gtk4::Orientation::Horizontal, 5.0, 100.0, 1.0);
    lighten_scale.set_width_request(200);
    lighten_scale.set_valign(gtk4::Align::Center);
    lighten_scale.set_draw_value(true);
    lighten_scale.set_value_pos(gtk4::PositionType::Right);
    lighten_scale.set_format_value_func(|_, v| format!("{v:.0}%"));
    strength_row.add_suffix(&lighten_scale);
    lighten_row.add_row(&strength_row);
    let edges_row = adw::SwitchRow::new();
    edges_row.set_title("Clear dark edges");
    edges_row.set_subtitle("The scanner's shadow round the page and down the spine");
    lighten_row.add_row(&edges_row);
    scan_group.add(&lighten_row);
    page.add(&scan_group);

    let ((paper_w, paper_h), _) = sheet();
    let sheet_picture = gtk4::Picture::new();
    sheet_picture.set_content_fit(gtk4::ContentFit::Fill);
    sheet_picture.set_can_shrink(true);
    sheet_picture.add_css_class("card");
    let sheet_frame = gtk4::AspectFrame::new(0.5, 0.5, (paper_w / paper_h) as f32, false);
    sheet_frame.set_child(Some(&sheet_picture));
    sheet_frame.set_vexpand(true);
    let prev_sheet = gtk4::Button::from_icon_name("go-previous-symbolic");
    prev_sheet.set_tooltip_text(Some("Previous sheet"));
    let next_sheet = gtk4::Button::from_icon_name("go-next-symbolic");
    next_sheet.set_tooltip_text(Some("Next sheet"));
    for b in [&prev_sheet, &next_sheet] {
        b.add_css_class("flat");
        b.add_css_class("circular");
    }
    let sheet_label = gtk4::Label::new(None);
    sheet_label.add_css_class("caption");
    sheet_label.set_hexpand(true);
    sheet_label.set_ellipsize(pango::EllipsizeMode::End);
    let sheet_nav = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    sheet_nav.append(&prev_sheet);
    sheet_nav.append(&sheet_label);
    sheet_nav.append(&next_sheet);
    let sheet_hint = gtk4::Label::new(None);
    sheet_hint.add_css_class("caption");
    sheet_hint.add_css_class("dim-label");
    sheet_hint.set_wrap(true);
    sheet_hint.set_justify(gtk4::Justification::Center);
    let show_removed = gtk4::ToggleButton::with_label("Show what’s removed");
    show_removed.add_css_class("flat");
    show_removed.set_halign(gtk4::Align::Center);
    show_removed.set_tooltip_text(Some(
        "Marks the colour taken out with a grey check. It prints as white paper.",
    ));
    let pane = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    pane.set_width_request(320);
    pane.set_margin_top(18);
    pane.set_margin_bottom(18);
    pane.set_margin_start(18);
    pane.set_margin_end(18);
    pane.append(&sheet_frame);
    pane.append(&sheet_nav);
    pane.append(&sheet_hint);
    pane.append(&show_removed);
    let pane_rule = gtk4::Separator::new(gtk4::Orientation::Vertical);
    let body = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    body.append(&pane);
    body.append(&pane_rule);
    toasts.set_child(Some(&page));
    body.append(&toasts);

    {
        let l = look.borrow();
        face_row.set_selected(Face::ALL.iter().position(|f| *f == l.face).unwrap_or(0) as u32);
        size_row.set_value(l.size);
        spacing_row.set_value(l.line_spacing);
        justify_row.set_active(l.justify);
        margin_row.set_value(l.margin_mm);
        fit_row.set_selected(if l.fit == Fit::Page { 0 } else { 1 });
        header_row.set_active(l.header);
        numbers_row.set_active(l.page_numbers);
        cite_row.set_active(l.cite);
        stamp_row.set_active(l.stamp);
        marks_row.set_active(l.marks);
        lighten_scale.set_value(l.lighten * 100.0);
        edges_row.set_active(l.clear_edges);
        lighten_row.set_enable_expansion(l.lighten_on == Some(true));
        lighten_row.set_expanded(l.lighten_on == Some(true));
    }

    let scopes = Rc::new(scopes);
    let scope_of = {
        let scopes = scopes.clone();
        let scope_row = scope_row.clone();
        move || scopes[(scope_row.selected() as usize).min(scopes.len() - 1)]
    };
    let chosen = {
        let request = request.clone();
        let range_row = range_row.clone();
        let scope_of = scope_of.clone();
        Rc::new(move || -> Result<Vec<u32>, String> {
            match &request.pages {
                Some(p) => pages_for(scope_of(), p, &range_row.text()),
                None => Ok(Vec::new()),
            }
        })
    };

    // What the controls say now; saved only when something is printed.
    let collect = {
        let look = look.clone();
        let face_row = face_row.clone();
        let size_row = size_row.clone();
        let spacing_row = spacing_row.clone();
        let justify_row = justify_row.clone();
        let margin_row = margin_row.clone();
        let fit_row = fit_row.clone();
        let header_row = header_row.clone();
        let numbers_row = numbers_row.clone();
        let cite_row = cite_row.clone();
        let stamp_row = stamp_row.clone();
        let marks_row = marks_row.clone();
        let lighten_scale = lighten_scale.clone();
        let lighten_row = lighten_row.clone();
        let edges_row = edges_row.clone();
        let colour_rows = colour_rows.clone();
        Rc::new(move || {
            let mut l = look.borrow_mut();
            l.face = Face::ALL[(face_row.selected() as usize).min(Face::ALL.len() - 1)];
            l.size = size_row.value();
            l.line_spacing = spacing_row.value();
            l.justify = justify_row.is_active();
            l.margin_mm = margin_row.value();
            l.fit = if fit_row.selected() == 0 {
                Fit::Page
            } else {
                Fit::Actual
            };
            l.header = header_row.is_active();
            l.page_numbers = numbers_row.is_active();
            l.cite = cite_row.is_active();
            l.stamp = stamp_row.is_active();
            l.marks = marks_row.is_active();
            l.lighten_on = Some(lighten_row.enables_expansion());
            l.lighten = lighten_scale.value() / 100.0;
            l.clear_edges = edges_row.is_active();
            l.recolour = colour_rows.settings();
            let clamped = l.clone().clamped();
            *l = clamped.clone();
            clamped
        })
    };

    // The sheet preview: which sheet of the job is shown, the page it holds rendered once off the
    // GTK thread, and whether the reader is holding it down to see the page untouched.
    let sheet_index = Rc::new(Cell::new(0usize));
    let base: Rc<RefCell<Option<PageImage>>> = Rc::new(RefCell::new(None));
    let comparing = Rc::new(Cell::new(false));
    let paint: Rc<dyn Fn()> = {
        let request = request.clone();
        let scope_of = scope_of.clone();
        let chosen = chosen.clone();
        let collect = collect.clone();
        let sheet_index = sheet_index.clone();
        let base = base.clone();
        let comparing = comparing.clone();
        let sheet_picture = sheet_picture.clone();
        let sheet_label = sheet_label.clone();
        let sheet_hint = sheet_hint.clone();
        let prev_sheet = prev_sheet.clone();
        let next_sheet = next_sheet.clone();
        let lighten_row = lighten_row.clone();
        let colour_rows = colour_rows.clone();
        let show_removed = show_removed.clone();
        Rc::new(move || {
            let scope = scope_of();
            let look = collect();
            let mut index = sheet_index.get();
            let mut sheets = 0;
            let mut hint = String::new();
            show_removed.set_visible(false);
            match (scope, &request.selection, &request.pages) {
                (Scope::Selection, Some(selection), _) => {
                    let text = unwrap_lines(&selection.text);
                    let texture = preview_sheet(|cr, layouts, size| {
                        let area = Frame::of(&look).body(size);
                        let set = typeset(layouts(), &text, &look, area);
                        sheets = set.pages.len();
                        index = index.min(sheets.saturating_sub(1));
                        draw_text_sheet(
                            cr,
                            layouts,
                            size,
                            &set,
                            index,
                            &request.title,
                            selection.locator.as_deref(),
                            &look,
                        );
                    });
                    sheet_picture.set_paintable(texture.as_ref());
                    sheet_label.set_text(&match sheets {
                        0 | 1 => "One sheet".to_string(),
                        n => format!("Sheet {} of {n}", index + 1),
                    });
                }
                (s, _, Some(p)) if s.prints_pages() => {
                    let Ok(pages) = chosen() else {
                        sheet_picture.set_paintable(None::<&gdk::Paintable>);
                        sheet_label.set_text("");
                        sheet_hint.set_text("");
                        prev_sheet.set_sensitive(false);
                        next_sheet.set_sensitive(false);
                        return;
                    };
                    sheets = pages.len();
                    index = index.min(sheets.saturating_sub(1));
                    let Some(&target) = pages.get(index) else {
                        return;
                    };
                    let name = crate::page_numbers::name(&p.labels, target);
                    sheet_label.set_text(&if sheets == 1 {
                        format!("Page {name}")
                    } else {
                        format!("Sheet {} of {sheets} · page {name}", index + 1)
                    });
                    let guard = base.borrow();
                    if let Some(image) = guard.as_ref().filter(|i| i.page == target) {
                        let held = comparing.get();
                        let shown = Look {
                            lighten_on: Some(look.lighten_on == Some(true) && !held),
                            recolour: crate::print_colours::Recolour {
                                on: look.recolour.on && !held,
                                ..look.recolour.clone()
                            },
                            ..look.clone()
                        };
                        let marks: Vec<&PageMark> = if look.marks && !held {
                            p.marks.iter().filter(|m| m.page == target).collect()
                        } else {
                            Vec::new()
                        };
                        let stamp = look.stamp.then(|| name.clone());
                        let mut rgba = image.rgba.clone();
                        let removed = prepare_pixels(&mut rgba, image.width as usize, &shown);
                        if let Some(removed) = &removed {
                            colour_rows.set_coverage(&removed.counts, removed.amount.len());
                            if show_removed.is_active() {
                                crate::print_colours::mark_removed(
                                    &mut rgba,
                                    image.width as usize,
                                    removed,
                                );
                            }
                        }
                        let texture = page_surface(rgba, image.width, image.height).and_then(|s| {
                            preview_sheet(|cr, layouts, size| {
                                draw_page_sheet(
                                    cr,
                                    layouts,
                                    size,
                                    &s,
                                    image.pt,
                                    &shown,
                                    &marks,
                                    stamp.as_deref(),
                                )
                            })
                        });
                        sheet_picture.set_paintable(texture.as_ref());
                        let grey = crate::print_pages::looks_grey(image.paper);
                        lighten_row.set_subtitle(if grey && look.lighten_on != Some(true) {
                            "This page would print grey. Lightening saves ink and makes it \
                             easier to read."
                        } else {
                            LIGHTEN_ABOUT
                        });
                        let page_marks = p.marks.iter().any(|m| m.page == target);
                        let recoloured = look.recolour.active();
                        show_removed.set_visible(recoloured);
                        hint = if colour_rows.picking() {
                            "Click a colour on the sheet to print it as white".to_string()
                        } else {
                            let what = match look.recolour.colours.len() {
                                _ if !recoloured => String::new(),
                                1 => "One colour prints as white. ".to_string(),
                                n => format!("{n} colours print as white. "),
                            };
                            if recoloured
                                || look.lighten_on == Some(true)
                                || (look.marks && page_marks)
                            {
                                format!("{what}Hold the sheet to see the page untouched")
                            } else {
                                String::new()
                            }
                        };
                    }
                }
                _ => {}
            }
            sheet_index.set(index);
            sheet_hint.set_text(&hint);
            prev_sheet.set_sensitive(index > 0);
            next_sheet.set_sensitive(index + 1 < sheets);
        })
    };
    let wanted_page: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let redraw: Rc<dyn Fn()> = {
        let request = request.clone();
        let scope_of = scope_of.clone();
        let chosen = chosen.clone();
        let sheet_index = sheet_index.clone();
        let base = base.clone();
        let paint = paint.clone();
        Rc::new(move || {
            let target = match (&request.pages, scope_of().prints_pages(), chosen()) {
                (Some(p), true, Ok(pages)) => pages
                    .get(sheet_index.get().min(pages.len().saturating_sub(1)))
                    .map(|&t| (p.path.clone(), t)),
                _ => None,
            };
            paint();
            let Some((path, target)) = target else { return };
            if base.borrow().as_ref().is_some_and(|b| b.page == target)
                || wanted_page.replace(target) == target
            {
                return;
            }
            let base = base.clone();
            let paint = paint.clone();
            let wanted = wanted_page.clone();
            glib::spawn_future_local(async move {
                let done = gtk4::gio::spawn_blocking(move || {
                    crate::clip::render_page(&path, target, PREVIEW_PX_PER_PT)
                })
                .await;
                if wanted.get() != target {
                    return;
                }
                if let Ok(Some((clip, pt_w, pt_h))) = done {
                    let paper = crate::print_pages::paper_level(&clip.rgba);
                    *base.borrow_mut() = Some(PageImage {
                        page: target,
                        rgba: clip.rgba,
                        width: clip.width,
                        height: clip.height,
                        pt: (pt_w, pt_h),
                        paper,
                    });
                    paint();
                }
            });
        })
    };
    for (button, step) in [(&prev_sheet, -1isize), (&next_sheet, 1)] {
        let sheet_index = sheet_index.clone();
        let redraw = redraw.clone();
        button.connect_clicked(move |_| {
            sheet_index.set(sheet_index.get().saturating_add_signed(step));
            redraw();
        });
    }
    {
        // A drag gesture, not a click: a click gives up on a press held past the double-click
        // time, and this one is held for as long as the reader looks.
        let press = gtk4::GestureDrag::new();
        let held = {
            let comparing = comparing.clone();
            let paint = paint.clone();
            move |on: bool| {
                if comparing.replace(on) != on {
                    paint();
                }
            }
        };
        let pick_at = {
            let base = base.clone();
            let collect = collect.clone();
            let colour_rows = colour_rows.clone();
            let sheet_picture = sheet_picture.clone();
            move |x: f64, y: f64| {
                let ((paper_w, paper_h), [left, top, aw, ah]) = sheet();
                let (w, h) = (sheet_picture.width() as f64, sheet_picture.height() as f64);
                if w <= 0.0 || h <= 0.0 {
                    return;
                }
                let look = collect();
                let at = (x / w * paper_w - left, y / h * paper_h - top);
                let colour = base.borrow().as_ref().and_then(|image| {
                    let (fx, fy) = crate::print_sheet::page_at((aw, ah), image.pt, &look, at)?;
                    crate::print_colours::sample(&image.rgba, image.width, image.height, fx, fy)
                });
                if let Some(colour) = colour {
                    colour_rows.add(colour);
                }
            }
        };
        let down = held.clone();
        let picking = colour_rows.clone();
        press.connect_drag_begin(move |_, x, y| {
            if picking.picking() {
                pick_at(x, y);
            } else {
                down(true);
            }
        });
        let up = held.clone();
        press.connect_drag_end(move |_, _, _| up(false));
        press.connect_cancel(move |_, _| held(false));
        sheet_picture.add_controller(press);
    }
    {
        let sheet_picture = sheet_picture.clone();
        let repaint = paint.clone();
        colour_rows.pick.connect_toggled(move |pick| {
            sheet_picture.set_cursor_from_name(pick.is_active().then_some("crosshair"));
            repaint();
        });
        let repaint = paint.clone();
        show_removed.connect_toggled(move |_| repaint());
        colour_rows.on_change(redraw.clone());
    }

    let print_button = gtk4::Button::with_label("Print…");
    print_button.add_css_class("suggested-action");

    let update_summary = {
        let request = request.clone();
        let summary_row = summary_row.clone();
        let summary_icon = summary_icon.clone();
        let range_row = range_row.clone();
        let marks_row = marks_row.clone();
        let scope_of = scope_of.clone();
        let chosen = chosen.clone();
        let print_button = print_button.clone();
        Rc::new(move || {
            let scope = scope_of();
            let (title, subtitle, ok) = match (scope, &request.pages) {
                (Scope::Selection, _) => (
                    "The selected text".to_string(),
                    Some("Set afresh in the typeface below, as paragraphs".to_string()),
                    true,
                ),
                (Scope::Chapter, _) => (
                    "This chapter".to_string(),
                    Some("As the reader shows it".to_string()),
                    true,
                ),
                (_, Some(p)) => match chosen() {
                    Ok(pages) => {
                        let wanted: std::collections::HashSet<u32> =
                            pages.iter().copied().collect();
                        let marked = p.marks.iter().filter(|m| wanted.contains(&m.page)).count();
                        marks_row.set_subtitle(&match marked {
                            0 => "None on these pages".to_string(),
                            1 => "One on these pages".to_string(),
                            n => format!("{n} on these pages"),
                        });
                        let (head, note) = crate::print_pages::summarize(&p.labels, &pages);
                        (head, note, true)
                    }
                    Err(why) => {
                        let hint = if printed {
                            "Use the numbers printed on the pages, like 12-30 or iv. For a page \
                             of the file itself, put it in brackets: (14)."
                                .to_string()
                        } else {
                            format!("The document has pages 1 to {}.", p.count)
                        };
                        (why, Some(hint), false)
                    }
                },
                _ => (String::new(), None, true),
            };
            summary_row.set_title(&title);
            summary_row.set_subtitle(subtitle.as_deref().unwrap_or(""));
            summary_icon.set_icon_name(Some(if ok {
                "document-print-symbolic"
            } else {
                "dialog-warning-symbolic"
            }));
            if ok {
                range_row.remove_css_class("error");
                summary_row.remove_css_class("error");
            } else {
                range_row.add_css_class("error");
                summary_row.add_css_class("error");
            }
            print_button.set_sensitive(ok);
        })
    };
    let sync = {
        let update_summary = update_summary.clone();
        let redraw = redraw.clone();
        let sheet_index = sheet_index.clone();
        let stamp_row = stamp_row.clone();
        let marks_row = marks_row.clone();
        let scan_group = scan_group.clone();
        let range_row = range_row.clone();
        let text_group = text_group.clone();
        let fit_row = fit_row.clone();
        let header_row = header_row.clone();
        let numbers_row = numbers_row.clone();
        let cite_row = cite_row.clone();
        let layout_group = layout_group.clone();
        let margin_row = margin_row.clone();
        let pane = pane.clone();
        let pane_rule = pane_rule.clone();
        let scope_of = scope_of.clone();
        let colour_rows = colour_rows.clone();
        move || {
            let scope = scope_of();
            let text = scope == Scope::Selection;
            let pages = scope.prints_pages();
            range_row.set_visible(scope == Scope::Range);
            text_group.set_visible(text);
            layout_group.set_visible(text || pages);
            fit_row.set_visible(pages);
            header_row.set_visible(text);
            numbers_row.set_visible(text);
            cite_row.set_visible(text);
            margin_row.set_visible(text || pages);
            stamp_row.set_visible(pages);
            marks_row.set_visible(pages && has_marks);
            scan_group.set_visible(pages);
            if !pages {
                colour_rows.pick.set_active(false);
            }
            pane.set_visible(text || pages);
            pane_rule.set_visible(text || pages);
            update_summary();
            sheet_index.set(0);
            redraw();
        }
    };
    sync();
    range_row.connect_changed({
        let sync = sync.clone();
        move |_| sync()
    });
    scope_row.connect_selected_notify({
        let sync = sync.clone();
        let range_row = range_row.clone();
        let scope_of = scope_of.clone();
        move |_| {
            sync();
            if scope_of() == Scope::Range {
                range_row.grab_focus();
            }
        }
    });
    {
        let r = redraw.clone();
        face_row.connect_selected_notify(move |_| r());
        let r = redraw.clone();
        fit_row.connect_selected_notify(move |_| r());
        for spin in [&size_row, &spacing_row, &margin_row] {
            let r = redraw.clone();
            spin.connect_value_notify(move |_| r());
        }
        for switch in [
            &justify_row,
            &header_row,
            &numbers_row,
            &cite_row,
            &stamp_row,
            &marks_row,
            &edges_row,
        ] {
            let r = redraw.clone();
            switch.connect_active_notify(move |_| r());
        }
        let r = redraw.clone();
        lighten_row.connect_enable_expansion_notify(move |_| r());
        let r = redraw.clone();
        lighten_scale.connect_value_changed(move |_| r());
    }

    let go = {
        let dialog = dialog.clone();
        let parent = parent.clone();
        let request = request.clone();
        let chosen = chosen.clone();
        let scope_of = scope_of.clone();
        move |action: gtk4::PrintOperationAction| {
            let look = collect();
            let scope = scope_of();
            match (scope, &request.pages, &request.selection) {
                (Scope::Selection, _, Some(selection)) => {
                    look.save();
                    dialog.close();
                    run_text_job(&parent, action, &request.title, selection, &look);
                }
                (Scope::Chapter, _, _) => {
                    dialog.close();
                    if let Some(run) = &request.chapter {
                        run(&parent);
                    }
                }
                (_, Some(p), _) => {
                    if let Ok(pages) = chosen() {
                        look.save();
                        crate::print_colours::remember(&p.path, &look.recolour);
                        dialog.close();
                        run_pages_job(&parent, action, &request.title, p, pages, &look);
                    }
                }
                _ => {}
            }
        }
    };
    {
        let go = go.clone();
        range_row.connect_entry_activated(move |_| go(gtk4::PrintOperationAction::PrintDialog));
    }

    let toolbar = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.set_show_end_title_buttons(false);
    header.set_show_start_title_buttons(false);
    let cancel = gtk4::Button::with_label("Cancel");
    {
        let dialog = dialog.clone();
        cancel.connect_clicked(move |_| dialog.close());
    }
    header.pack_start(&cancel);
    print_button.connect_clicked(move |_| go(gtk4::PrintOperationAction::PrintDialog));
    header.pack_end(&print_button);
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&body));
    dialog.set_content(Some(&toolbar));
    dialog.set_default_widget(Some(&print_button));

    let keys = gtk4::EventControllerKey::new();
    {
        let dialog = dialog.clone();
        let colour_rows = colour_rows.clone();
        let scope_of = scope_of.clone();
        keys.connect_key_pressed(move |_, key, _, state| {
            use gtk4::gdk::{Key, ModifierType};
            if key == Key::Escape {
                if colour_rows.picking() {
                    colour_rows.pick.set_active(false);
                } else {
                    dialog.close();
                }
                return glib::Propagation::Stop;
            }
            let ctrl = state.contains(ModifierType::CONTROL_MASK);
            let shift = state.contains(ModifierType::SHIFT_MASK);
            if ctrl && scope_of().prints_pages() {
                let done = match key.to_lower() {
                    Key::z if shift => Some(colour_rows.redo()),
                    Key::z => Some(colour_rows.undo()),
                    Key::y => Some(colour_rows.redo()),
                    _ => None,
                };
                if done.is_some() {
                    return glib::Propagation::Stop;
                }
            }
            glib::Propagation::Proceed
        });
    }
    dialog.add_controller(keys);
    dialog.present();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pages() -> Pages {
        Pages {
            path: PathBuf::new(),
            current: 5,
            count: 8,
            labels: ["i", "ii", "iii", "1", "2", "3", "4", "5"]
                .iter()
                .map(|s| Some(s.to_string()))
                .collect(),
            sections: vec![Section {
                title: "Chapter One".into(),
                first: 4,
                last: 6,
            }],
            marks: Vec::new(),
        }
    }

    #[test]
    fn each_scope_prints_its_pages() {
        let p = pages();
        assert_eq!(pages_for(Scope::Current, &p, ""), Ok(vec![5]));
        assert_eq!(pages_for(Scope::Section(0), &p, ""), Ok(vec![4, 5, 6]));
        assert_eq!(pages_for(Scope::Range, &p, "2-3"), Ok(vec![5, 6]));
        assert_eq!(pages_for(Scope::Range, &p, "(2)-(3)"), Ok(vec![2, 3]));
        assert_eq!(
            pages_for(Scope::All, &p, "nonsense").map(|v| v.len()),
            Ok(8)
        );
        assert!(pages_for(Scope::Range, &p, "9").is_err());
    }

    #[test]
    fn long_section_titles_are_shortened_in_the_menu() {
        let mut p = pages();
        p.sections[0].title = "A very long chapter title that goes on and on".into();
        let label = Scope::Section(0).label(Some(&p));
        assert!(label.starts_with("Section: A very long"));
        assert!(label.ends_with('…'));
    }

    #[test]
    fn page_line_breaks_are_unwrapped() {
        assert_eq!(
            unwrap_lines("The quick brown\nfox jumped over\n\nA new para-\ngraph here."),
            "The quick brown fox jumped over\n\nA new paragraph here."
        );
    }

    #[test]
    fn a_dash_before_a_capital_is_kept() {
        assert_eq!(unwrap_lines("well-\nKnown"), "well- Known");
    }

    #[test]
    fn look_survives_a_round_trip_and_clamps() {
        let l = Look {
            size: 500.0,
            ..Look::default()
        };
        assert_eq!(l.clamped().size, SIZE_RANGE.1);
        let json = serde_json::to_string(&Look::default()).unwrap();
        assert_eq!(
            serde_json::from_str::<Look>(&json).unwrap(),
            Look::default()
        );
    }

    #[test]
    fn settings_from_before_the_switch_keep_lightening_on() {
        let old: Look = serde_json::from_str(r#"{"lighten": 0.6}"#).unwrap();
        let old = old.clamped();
        assert_eq!(old.lighten_on, Some(true));
        assert!((old.lighten_strength() - 0.6).abs() < 1e-9);
        let off: Look = serde_json::from_str(r#"{"lighten": 0.0}"#).unwrap();
        let off = off.clamped();
        assert_eq!(off.lighten_strength(), 0.0);
        assert_eq!(off.lighten, LIGHTEN_DEFAULT);
    }
}
