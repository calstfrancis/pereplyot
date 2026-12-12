//! Shared tab host for the PDF/EPUB readers.
//!
//! By default, "Read" opens a new tab in one shared `Reader` window instead of its own
//! top-level window: before the PDFium singleton fix (see `fond_doc::bind_pdfium`), a second
//! independent reader window was a guaranteed crash the moment either reader closed, and
//! even with that fixed, a window per open document doesn't scale past two or three. A tab
//! can still be popped out to its own standalone window via [`ReaderTab::pop_out`] (wired to
//! a headerbar button by each reader), or dragged out of the tab bar: either way the page moves
//! to a new host window, and a `ReaderTab` handle (and the `pdf_hash`/`hash`-keyed registry in
//! `lib.rs`) finds the page's current window and tab view from the page itself.

use std::cell::RefCell;
use std::rc::Rc;

use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

/// GObject data key `on_tab_closed` stashes its closure under, on the `TabPage` itself. Read
/// back by the generic `close-page` handler `new_tab_view` connects once per host window.
const ON_CLOSE_DATA_KEY: &str = "fond-reader-on-close";

/// GObject data key `set_tab_header` stashes a page's header content under (see
/// `TabHeaderContent`) — read back both by the per-window `selected-page` handler
/// `new_tab_view` connects, and by `set_tab_header` itself for an immediate apply when the
/// page setting it is already the selected one.
const HEADER_CONTENT_DATA_KEY: &str = "fond-reader-header-content";

/// GObject data key the three shared header slot boxes (see `HeaderSlots`) are stashed under
/// on the host `adw::Window` itself, so `set_tab_header` can reach them from just a
/// `ReaderTab` without `new_tab_view` having to hand out a second return value everywhere.
const HEADER_SLOTS_DATA_KEY: &str = "fond-reader-header-slots";

/// `TabPage` data key for the tab's keyboard shortcut handler — see `set_tab_key_handler`.
/// `TabPage`/window data key for the host window's `adw::ToastOverlay`.
const TOAST_DATA_KEY: &str = "fond-reader-toasts";

const KEY_HANDLER_DATA_KEY: &str = "fond-reader-key-handler";
const TAB_MENU_DATA_KEY: &str = "fond-reader-tab-menu";
const FOCUS_REGIONS_DATA_KEY: &str = "fond-reader-focus-regions";

type TabMenu = Rc<dyn Fn(&gtk4::Box, &gtk4::Popover)>;
type FocusRegions = Rc<dyn Fn() -> Vec<Option<gtk4::Widget>>>;
const CITE_BUTTON_DATA_KEY: &str = "fond-reader-cite-button";

type KeyHandler = Rc<dyn Fn(gtk4::gdk::Key, gtk4::gdk::ModifierType) -> glib::Propagation>;

/// One tab's contribution to the shared host header: built once by the reader (`pdf.rs`/
/// `epub.rs`) as three independent widgets — normally the same sidebar/undo/redo cluster,
/// document-title widget, and end-of-header controls cluster each reader used to pack into
/// its own nested `HeaderBar` — and handed to [`set_tab_header`] instead of packed directly.
/// Only the *currently selected* tab's content actually lives inside the host header's slot
/// boxes at any moment; switching tabs unparents the outgoing set and reparents this one, so
/// nothing needs rebuilding on every tab switch, just reparenting.
struct TabHeaderContent {
    start: gtk4::Widget,
    title: gtk4::Widget,
    end: gtk4::Widget,
}

/// The three always-present, always-empty-until-filled boxes packed into the host header
/// once, in `new_tab_view` — swapping tabs only ever adds/removes children of these, the
/// boxes themselves never move.
#[derive(Clone)]
struct HeaderSlots {
    start: gtk4::Box,
    title: gtk4::Box,
    end: gtk4::Box,
}

fn clear_box(b: &gtk4::Box) {
    while let Some(child) = b.first_child() {
        b.remove(&child);
    }
}

/// Repopulate `slots` from whichever page is currently selected in `view` — called on every
/// `selected-page` change, and once immediately by [`set_tab_header`] when a page sets its
/// header content while already selected (its own first open, most commonly).
fn apply_selected_header(view: &adw::TabView, slots: &HeaderSlots) {
    clear_box(&slots.start);
    clear_box(&slots.title);
    clear_box(&slots.end);
    if let Some(page) = view.selected_page() {
        unsafe {
            if let Some(content) = page.data::<TabHeaderContent>(HEADER_CONTENT_DATA_KEY) {
                let content = content.as_ref();
                slots.start.append(&content.start);
                slots.title.append(&content.title);
                slots.end.append(&content.end);
            }
        }
    }
}

thread_local! {
    // The default shared reader window + its tab view, created lazily on the first reader
    // opened and cleared here as soon as it closes (its last tab closed, or the user closed
    // the window directly) — so the *next* "Read" after every reader was closed starts a
    // fresh window rather than trying to resurrect a dead one.
    static HOME_SHOWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static MAIN_HOST: RefCell<Option<(gtk4::Window, adw::TabView)>> = const { RefCell::new(None) };
    // Optional bottom-right status-bar widget an embedding app can ask every reader host
    // window (the shared one and any popped-out ones) to carry — see `set_host_footer`.
    static HOST_MENU: RefCell<Option<Rc<dyn Fn() -> gtk4::Popover>>> = const { RefCell::new(None) };
    static HOST_FOOTER: RefCell<Option<Rc<dyn Fn() -> gtk4::Widget>>> = const { RefCell::new(None) };
}

/// Reserve a widget to show at the bottom right of every reader host window's status bar —
/// built fresh per window via `factory`, since the same widget can't live in two windows at
/// once (the shared host and any windows popped out via [`ReaderTab::pop_out`] each need
/// their own instance). This crate is shared across Pereplyot, Kartoteka, and Sputnik, and
/// only Pereplyot wants this (its version/changelog button — Kartoteka and Sputnik already
/// show their own on their own main window instead, and this crate has no way to build an
/// app-specific `CARGO_PKG_VERSION`/`CHANGELOG.md` button itself), so the slot defaults to
/// unset and the status bar simply isn't shown at all unless an app opts in. Call this once,
/// before opening the first reader tab — the host window is built lazily on first use and
/// its bottom bar isn't rebuilt afterward.
pub fn set_host_footer(factory: impl Fn() -> gtk4::Widget + 'static) {
    HOST_FOOTER.with(|cell| *cell.borrow_mut() = Some(Rc::new(factory)));
}

/// The app's rows for the ≡ menu at the far end of every reader host window's header, built
/// fresh per window. The selected tab's document rows (see [`set_tab_menu`]) go above them, so
/// each window has one menu. Matters too when the reader was launched by another app and the
/// app's own window was never shown.
pub fn set_host_menu(factory: impl Fn() -> gtk4::Popover + 'static) {
    HOST_MENU.with(|cell| *cell.borrow_mut() = Some(Rc::new(factory)));
}

/// Build a fresh instance of the reserved footer widget (see `set_host_footer`), if the
/// embedding app registered one. Each reader appends this into its own per-tab bottom status
/// bar rather than the host window adding a second, separate bottom bar of its own — one
/// merged status bar per tab instead of the host's status bar stacking below each reader's.
pub fn host_footer_widget() -> Option<gtk4::Widget> {
    HOST_FOOTER.with(|cell| cell.borrow().as_ref().map(|f| f()))
}

/// A handle to one reader's tab: parent window for its own nested dialogs/popovers, and a
/// way to close or re-present just this tab without knowing whether it's living in the
/// shared host window or one popped out on its own.
#[derive(Clone)]
pub struct ReaderTab {
    page: adw::TabPage,
}

impl ReaderTab {
    fn new(page: adw::TabPage) -> Self {
        Self { page }
    }

    fn tab_view(&self) -> Option<adw::TabView> {
        self.page
            .child()
            .ancestor(adw::TabView::static_type())
            .and_then(|w| w.downcast().ok())
    }

    /// The window this tab is in right now.
    pub fn host_window(&self) -> gtk4::Window {
        self.page
            .child()
            .root()
            .and_then(|r| r.downcast().ok())
            .or_else(|| MAIN_HOST.with(|c| c.borrow().as_ref().map(|(h, _)| h.clone())))
            .expect("a reader tab always has a window")
    }

    pub fn window_handle(&self) -> HostWindow {
        HostWindow(self.clone())
    }

    /// Select this tab and raise its window.
    pub fn present(&self) {
        if let Some(view) = self.tab_view() {
            view.set_selected_page(&self.page);
        }
        self.host_window().present();
    }

    /// Close just this tab (confirms immediately — there is nothing here to confirm).
    pub fn close(&self) {
        if let Some(view) = self.tab_view() {
            view.close_page(&self.page);
        }
    }

    /// Move this tab out of its current window into a brand-new standalone one — the
    /// explicit counterpart to dragging a tab out of the bar.
    pub fn pop_out(&self, parent: &adw::ApplicationWindow) -> ReaderTab {
        let (new_host, new_view) = new_tab_view(parent);
        if let Some(view) = self.tab_view() {
            view.transfer_page(&self.page, &new_view, 0);
        }
        new_host.present();
        self.clone()
    }
}

/// Flip the host window between fullscreen and normal, swapping the header button's icon
/// and tooltip to match — `adw::Window` (like `gtk4::Window`) tracks fullscreen state itself
/// via `is_fullscreen`, so this just reads it back rather than keeping a separate bool.
/// Fullscreen on or off for a reader window (F11, the header button, View → Fullscreen).
pub fn toggle_fullscreen(host: &gtk4::Window) {
    if host.is_fullscreen() {
        host.unfullscreen();
    } else {
        host.fullscreen();
    }
}

/// Build a reader host window: an `adw::Window` with a header bar, a tab bar, and an
/// `adw::TabView` filling the rest — used both for the shared default window and for every
/// popped-out one, so both look and behave identically.
fn new_tab_view(parent: &impl IsA<gtk4::Window>) -> (adw::Window, adw::TabView) {
    let host = adw::Window::new();
    host.set_title(Some("Reader"));
    host.set_transient_for(Some(parent));
    host.set_default_size(1000, 820);
    let target = host.clone();
    let tab_view = wire_host(host.upcast_ref(), move |content| {
        target.set_content(Some(content))
    });
    (host, tab_view)
}

/// Fill `host` — any top-level window — with the header, tab bar and tab view every reader host
/// has, and wire its handlers. `set_content` puts the finished toolbar view into the window,
/// which `adw::Window` and `adw::ApplicationWindow` each do with a method of their own.
fn wire_host(host: &gtk4::Window, set_content: impl FnOnce(&adw::ToolbarView)) -> adw::TabView {
    let host = host.clone();
    let tab_view = adw::TabView::new();
    let tab_bar = adw::TabBar::new();
    tab_bar.set_view(Some(&tab_view));
    if std::env::var_os("PEREPLYOT_NO_TABBAR").is_some() {
        tab_bar.set_visible(false);
    }

    let toolbar = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.add_css_class("fond-chrome");

    if let Some(popover) = HOST_MENU.with(|cell| cell.borrow().as_ref().map(|f| f())) {
        header.pack_end(&main_menu(&popover, &tab_view));
    }

    // The currently-selected tab's own controls (sidebar/undo/redo, document title, and its
    // end-of-header cluster) — each reader hands these to `set_tab_header` instead of
    // packing them into a nested `HeaderBar` of its own, so there is exactly one header row
    // total instead of the host's window-level row plus a second, per-tab one underneath it.
    // The boxes below are the only thing ever packed here; swapping tabs only reparents their
    // children (`apply_selected_header`), never touches these three.
    let header_start = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    let header_title = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    let header_end = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    header.pack_start(&header_start);
    header.set_title_widget(Some(&header_title));
    // Packed after the ≡ menu above, so (pack_end's reversed order) it lands just left of it:
    // the window-level menu stays outermost, tab controls inward.
    header.pack_end(&header_end);
    let header_slots = HeaderSlots {
        start: header_start,
        title: header_title,
        end: header_end,
    };
    unsafe {
        host.set_data(HEADER_SLOTS_DATA_KEY, header_slots.clone());
    }

    {
        let host_for_key = host.clone();
        let key_controller = gtk4::EventControllerKey::new();
        key_controller.connect_key_pressed(move |_, keyval, _keycode, modifiers| {
            if keyval == gtk4::gdk::Key::F11 {
                toggle_fullscreen(host_for_key.upcast_ref());
                return glib::Propagation::Stop;
            }
            if keyval == gtk4::gdk::Key::question
                && modifiers.contains(gtk4::gdk::ModifierType::CONTROL_MASK)
            {
                crate::shortcuts::show(&host_for_key);
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        host.add_controller(key_controller);
    }

    // The selected tab's page-turn/bookmark/undo keys, caught at the window in the capture
    // phase so they work wherever focus happens to be in this window — the shared header,
    // the tab bar, or nowhere at all — not only inside the tab's own content. Open popovers
    // (menus, drop-downs, the annotation editor) are left alone: their own arrow-key and
    // Space handling is what someone in a menu expects.
    {
        let key_controller = gtk4::EventControllerKey::new();
        key_controller.set_propagation_phase(gtk4::PropagationPhase::Capture);
        let host_weak = host.downgrade();
        let tab_view_for_keys = tab_view.clone();
        let header_for_keys = header.clone();
        key_controller.connect_key_pressed(move |_, keyval, _keycode, modifiers| {
            let in_popover = host_weak
                .upgrade()
                .and_then(|h| gtk4::prelude::GtkWindowExt::focus(&h))
                .is_some_and(|w| w.ancestor(gtk4::Popover::static_type()).is_some());
            if in_popover {
                return glib::Propagation::Proceed;
            }
            let Some(page) = tab_view_for_keys.selected_page() else {
                return glib::Propagation::Proceed;
            };
            if keyval == gtk4::gdk::Key::F6 {
                let regions = unsafe {
                    page.data::<FocusRegions>(FOCUS_REGIONS_DATA_KEY)
                        .map(|r| r.as_ref().clone())
                };
                if let (Some(regions), Some(host)) = (regions, host_weak.upgrade()) {
                    let mut list: Vec<gtk4::Widget> = regions().into_iter().flatten().collect();
                    list.push(header_for_keys.clone().upcast());
                    cycle_focus(
                        host.upcast_ref(),
                        &list,
                        modifiers.contains(gtk4::gdk::ModifierType::SHIFT_MASK),
                    );
                    return glib::Propagation::Stop;
                }
            }
            let only_ctrl = modifiers.contains(gtk4::gdk::ModifierType::CONTROL_MASK)
                && !modifiers.intersects(
                    gtk4::gdk::ModifierType::SHIFT_MASK | gtk4::gdk::ModifierType::ALT_MASK,
                );
            if only_ctrl && keyval == gtk4::gdk::Key::w && !page.is_pinned() {
                tab_view_for_keys.close_page(&page);
                return glib::Propagation::Stop;
            }
            if only_ctrl && keyval == gtk4::gdk::Key::_1 {
                if let Some(first) = tab_view_for_keys
                    .pages()
                    .item(0)
                    .and_downcast::<adw::TabPage>()
                {
                    if first.is_pinned() {
                        tab_view_for_keys.set_selected_page(&first);
                        return glib::Propagation::Stop;
                    }
                }
            }
            let ctrl_shift = modifiers.contains(
                gtk4::gdk::ModifierType::CONTROL_MASK | gtk4::gdk::ModifierType::SHIFT_MASK,
            ) && !modifiers.contains(gtk4::gdk::ModifierType::ALT_MASK);
            if ctrl_shift && matches!(keyval, gtk4::gdk::Key::c | gtk4::gdk::Key::C) {
                let cite = unsafe {
                    page.data::<gtk4::MenuButton>(CITE_BUTTON_DATA_KEY)
                        .map(|b| b.as_ref().clone())
                };
                if let Some(cite) = cite {
                    cite.popup();
                    return glib::Propagation::Stop;
                }
            }
            let handler = unsafe {
                page.data::<KeyHandler>(KEY_HANDLER_DATA_KEY)
                    .map(|h| h.as_ref().clone())
            };
            match handler {
                Some(handler) => handler(keyval, modifiers),
                None => glib::Propagation::Proceed,
            }
        });
        host.add_controller(key_controller);
    }

    toolbar.add_top_bar(&header);
    toolbar.add_top_bar(&tab_bar);

    {
        let slots = header_slots.clone();
        let window = host.downgrade();
        let base = host.title().map(|t| t.to_string()).unwrap_or_default();
        tab_view.connect_notify_local(Some("selected-page"), move |view, _| {
            apply_selected_header(view, &slots);
            // The window says which book it is showing, so a window list can tell them apart.
            let Some(window) = window.upgrade() else {
                return;
            };
            match view.selected_page() {
                Some(page) if !page.is_pinned() && !page.title().is_empty() => {
                    window.set_title(Some(&format!("{base} \u{2014} {}", page.title())));
                }
                _ => window.set_title(Some(&base)),
            }
        });
    }

    let toasts = adw::ToastOverlay::new();
    toasts.set_child(Some(&tab_view));
    unsafe {
        host.set_data(TOAST_DATA_KEY, toasts.clone());
    }
    toolbar.set_content(Some(&toasts));
    set_content(&toolbar);

    // Dropping a tab outside every tab bar asks for a window to put it in; without a handler
    // libadwaita logs a critical and refuses. `ReaderTab` finds its window from its page, so
    // the handle stays right after the move.
    {
        let host_weak = host.downgrade();
        tab_view.connect_create_window(move |_| {
            let parent = host_weak.upgrade()?;
            let (new_host, new_view) = new_tab_view(&parent);
            new_host.present();
            Some(new_view)
        });
    }

    // The last tab leaving this view (closed, or transferred out via drag/`pop_out`) closes
    // the now-empty window instead of leaving a stray blank "Reader" window behind.
    {
        let host_weak = host.downgrade();
        tab_view.connect_page_detached(move |view, _page, _position| {
            if view.n_pages() == 0 {
                if let Some(host) = host_weak.upgrade() {
                    host.close();
                }
            }
        });
    }

    // One generic close confirmation for every page this view will ever hold, rather than
    // each reader connecting (and having to reconnect on every `pop_out`/drag-detach) its
    // own: `on_tab_closed` stashes its cleanup closure on the `TabPage` itself, which travels
    // with the page across `transfer_page` calls, so looking it up here keeps working no
    // matter which window/view the page has moved through since it was opened. Always
    // confirms immediately — there is never anything here worth blocking a close over.
    tab_view.connect_close_page(move |view, page| {
        // Cloned out first: the hook may replace or drop the data it was stored in.
        let on_close = unsafe {
            page.data::<Rc<dyn Fn()>>(ON_CLOSE_DATA_KEY)
                .map(|h| h.as_ref().clone())
        };
        if let Some(on_close) = on_close {
            on_close();
        }
        view.close_page_finish(page, true);
        glib::Propagation::Stop
    });

    // If this is (or was) the shared default host, forget it on close so the next reader
    // opened builds a fresh one rather than reusing a window that's going away. A no-op for
    // a popped-out window, which was never stored here.
    {
        let tab_view_for_close = tab_view.clone();
        host.connect_close_request(move |window| {
            MAIN_HOST.with(|cell| {
                let mut slot = cell.borrow_mut();
                if slot.as_ref().map(|(h, _)| h == window).unwrap_or(false) {
                    *slot = None;
                }
            });
            // Closing the *window* (its own close button, or the app quitting) never fires
            // `TabView`'s `close-page` signal — that only runs for an explicit tab-close
            // (its own close button, `ReaderTab::close`, or a keyboard shortcut). Without
            // this, `on_tab_closed`'s hooks (save reading progress, unregister the open
            // reader) silently never ran for the single most common way anyone actually
            // closes a reader. Found 2026-09-22 verifying progress round-trips correctly
            // through a `HostOverride` — this doc comment on `on_tab_closed` claimed the
            // cascade already happened here; it didn't.
            let n = tab_view_for_close.n_pages();
            for i in 0..n {
                let Some(page) = tab_view_for_close
                    .pages()
                    .item(i as u32)
                    .and_downcast::<adw::TabPage>()
                else {
                    continue;
                };
                let on_close = unsafe {
                    page.data::<Rc<dyn Fn()>>(ON_CLOSE_DATA_KEY)
                        .map(|h| h.as_ref().clone())
                };
                if let Some(on_close) = on_close {
                    on_close();
                }
            }
            glib::Propagation::Proceed
        });
    }

    tab_view
}

/// Whether the user has looked at the home tab this session: an app that closes itself when its
/// last reader closes should not do so once they have been using it as a library.
pub fn home_was_shown() -> bool {
    HOME_SHOWN.with(|c| c.get())
}

/// Make `window` itself the shared reader host, with `home` as its first tab: pinned, always
/// there, and taking the header controls `start`, `title` and `end` while it is selected. Readers
/// opened afterwards become tabs beside it.
pub fn install_home(
    window: &adw::ApplicationWindow,
    home: &impl IsA<gtk4::Widget>,
    start: impl IsA<gtk4::Widget>,
    title: impl IsA<gtk4::Widget>,
    end: impl IsA<gtk4::Widget>,
) {
    let host: gtk4::Window = window.clone().upcast();
    let target = window.clone();
    let tab_view = wire_host(&host, move |content| target.set_content(Some(content)));
    MAIN_HOST.with(|cell| *cell.borrow_mut() = Some((host.clone(), tab_view.clone())));
    let page = tab_view.append(home);
    page.set_title("Library");
    page.set_icon(Some(&gtk4::gio::ThemedIcon::new("view-grid-symbolic")));
    tab_view.set_page_pinned(&page, true);
    {
        let home = page.clone();
        tab_view.connect_notify_local(Some("selected-page"), move |view, _| {
            if view.selected_page().as_ref() == Some(&home) {
                HOME_SHOWN.with(|c| c.set(true));
            }
        });
    }
    let tab = ReaderTab::new(page);
    set_tab_header(&tab, start, title, end);
}

/// Open `content` as a new tab in the shared reader window — creating it if this is the
/// first reader opened, or if the previous shared window has since closed — and select it.
/// `title` labels the tab. Does not present the window itself: callers still finish wiring
/// up the reader's own signal handlers afterward, exactly as when each reader was its own
/// top-level window, so presenting is left to the caller's own final `ReaderTab::present()`
/// once that's done.
pub fn open_reader_tab(
    parent: &adw::ApplicationWindow,
    title: &str,
    content: &impl IsA<gtk4::Widget>,
) -> ReaderTab {
    let (_, tab_view) = MAIN_HOST.with(|cell| {
        let mut slot = cell.borrow_mut();
        if let Some(existing) = slot.clone() {
            return existing;
        }
        let (host, view) = new_tab_view(parent);
        let created = (host.upcast::<gtk4::Window>(), view);
        *slot = Some(created.clone());
        created
    });

    let page = tab_view.append(content);
    page.set_title(title);
    tab_view.set_selected_page(&page);

    ReaderTab::new(page)
}

/// Run `on_close` once, when this tab is closed for good — its own tab-close button,
/// keyboard shortcut, or its host window closing (`new_tab_view`'s `close-request` handler
/// runs every open page's hook directly, since `TabView`'s own `close-page` signal doesn't
/// fire for a whole-window close). Runs as the close is confirmed, before anything is torn
/// down, so it's safe to touch the tab's own still-live widgets from `on_close` (e.g.
/// reading a WebView's scroll position) — the same timing a plain top-level reader window's
/// `close-request` gave each reader before tabs existed. See `new_tab_view`'s
/// `close-page`/`close-request` handlers for how this is actually invoked.
pub fn on_tab_closed(tab: &ReaderTab, on_close: impl Fn() + 'static) {
    let boxed: Rc<dyn Fn()> = Rc::new(on_close);
    unsafe {
        tab.page.set_data(ON_CLOSE_DATA_KEY, boxed);
    }
}

/// The tab's Cite button, for Ctrl+Shift+C to open while the tab is selected.
pub(crate) fn set_tab_cite_button(tab: &ReaderTab, button: &gtk4::MenuButton) {
    unsafe {
        tab.page.set_data(CITE_BUTTON_DATA_KEY, button.clone());
    }
}

/// Give this tab its rows in the window's ≡ menu: `fill` appends them to the box each time the
/// menu opens while this tab is selected, so they can follow the document's state.
pub fn set_tab_menu(tab: &ReaderTab, fill: impl Fn(&gtk4::Box, &gtk4::Popover) + 'static) {
    let boxed: TabMenu = Rc::new(fill);
    unsafe {
        tab.page.set_data(TAB_MENU_DATA_KEY, boxed);
    }
}

/// The window's ≡ button: "This document" (the selected tab's rows), then the app's.
fn main_menu(popover: &gtk4::Popover, tab_view: &adw::TabView) -> gtk4::MenuButton {
    let document = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    document.set_margin_top(6);
    document.set_margin_start(6);
    document.set_margin_end(6);
    let separator = gtk4::Separator::new(gtk4::Orientation::Horizontal);
    separator.set_margin_top(4);
    let outer = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    outer.append(&document);
    outer.append(&separator);
    if let Some(app_rows) = popover.child() {
        popover.set_child(gtk4::Widget::NONE);
        outer.append(&app_rows);
    }
    popover.set_child(Some(&outer));
    let tab_view = tab_view.downgrade();
    popover.connect_show(move |popover| {
        clear_box(&document);
        let fill = tab_view
            .upgrade()
            .and_then(|v| v.selected_page())
            .and_then(|page| unsafe {
                page.data::<TabMenu>(TAB_MENU_DATA_KEY)
                    .map(|f| f.as_ref().clone())
            });
        if let Some(fill) = fill {
            let heading = gtk4::Label::new(Some("This document"));
            heading.add_css_class("dim-label");
            heading.add_css_class("caption-heading");
            heading.set_xalign(0.0);
            heading.set_margin_start(6);
            document.append(&heading);
            fill(&document, popover);
        }
        let any = document.first_child().is_some();
        document.set_visible(any);
        separator.set_visible(any);
    });
    let button = gtk4::MenuButton::new();
    button.set_icon_name("open-menu-symbolic");
    button.set_tooltip_text(Some("Main menu"));
    button.update_property(&[gtk4::accessible::Property::Label("Main menu")]);
    button.add_css_class("flat");
    button.set_popover(Some(popover));
    button
}

/// The tab's panels, in F6 order (contents, page, notes, notebook, status bar); `None` or a
/// hidden one is skipped. The window's header comes last.
pub fn set_tab_focus_regions(
    tab: &ReaderTab,
    regions: impl Fn() -> Vec<Option<gtk4::Widget>> + 'static,
) {
    let boxed: FocusRegions = Rc::new(regions);
    unsafe {
        tab.page.set_data(FOCUS_REGIONS_DATA_KEY, boxed);
    }
}

/// Move focus to the next (or previous) region that can take it: a focusable region takes it
/// itself, any other its first focusable child.
fn cycle_focus(window: &gtk4::Window, regions: &[gtk4::Widget], back: bool) {
    let live: Vec<&gtk4::Widget> = regions
        .iter()
        .filter(|w| w.is_mapped() && w.is_sensitive())
        .collect();
    if live.is_empty() {
        return;
    }
    let n = live.len();
    let focus = gtk4::prelude::GtkWindowExt::focus(window);
    let current = focus
        .as_ref()
        .and_then(|f| live.iter().position(|r| f == *r || f.is_ancestor(*r)));
    for step in 1..=n {
        let i = match current {
            Some(c) if back => (c + n * 2 - step) % n,
            Some(c) => (c + step) % n,
            None if back => n - step,
            None => step - 1,
        };
        let region = live[i];
        if region.is_focusable() && region.grab_focus() {
            return;
        }
        if region.child_focus(gtk4::DirectionType::TabForward) {
            return;
        }
    }
}

/// Give this tab its keyboard shortcuts. The host window calls `handler` for every key press
/// while this tab is the selected one, before any focused widget sees it (see `new_tab_view`)
/// — return `Propagation::Stop` for a key it handled. Stored on the page itself, like
/// `on_tab_closed`'s hook, so it follows the tab through `pop_out`.
pub fn set_tab_key_handler(
    tab: &ReaderTab,
    handler: impl Fn(gtk4::gdk::Key, gtk4::gdk::ModifierType) -> glib::Propagation + 'static,
) {
    let boxed: KeyHandler = Rc::new(handler);
    unsafe {
        tab.page.set_data(KEY_HANDLER_DATA_KEY, boxed);
    }
}

/// Give this tab its header content — the sidebar/undo/redo cluster, the document-title
/// widget, and the end-of-header controls cluster a reader used to pack into its own nested
/// `HeaderBar` — for the shared host header to show whenever this tab is selected (see
/// `TabHeaderContent`). Stored on the page itself, like `on_tab_closed`'s hook, so it keeps
/// working across `pop_out`/drag-detach without needing to be set again. If this tab is
/// already the selected one (true for a freshly opened tab, since `open_reader_tab` selects
/// it before the caller gets a chance to call this), applies immediately rather than waiting
/// for a `selected-page` change that may never come.
pub fn set_tab_header(
    tab: &ReaderTab,
    start: impl IsA<gtk4::Widget>,
    title: impl IsA<gtk4::Widget>,
    end: impl IsA<gtk4::Widget>,
) {
    let content = TabHeaderContent {
        start: start.upcast(),
        title: title.upcast(),
        end: end.upcast(),
    };
    unsafe {
        tab.page.set_data(HEADER_CONTENT_DATA_KEY, content);
    }
    let Some(view) = tab.tab_view() else {
        return;
    };
    if view.selected_page().as_ref() == Some(&tab.page) {
        unsafe {
            if let Some(slots) = tab.host_window().data::<HeaderSlots>(HEADER_SLOTS_DATA_KEY) {
                apply_selected_header(&view, slots.as_ref());
            }
        }
    }
}

/// Show a toast in the reader host window the user is looking at (the active one, else any).
/// Returns false when no reader window is open, so the caller can fall back to its own.
pub fn toast_in_readers(message: &str) -> bool {
    toast_in_readers_with(message, None)
}

/// A toast button: its label and what it does.
pub type ToastAction<'a> = (&'a str, Rc<dyn Fn()>);

/// [`toast_in_readers`] with an optional action button.
pub fn toast_in_readers_with(message: &str, action: Option<ToastAction<'_>>) -> bool {
    let mut fallback: Option<adw::ToastOverlay> = None;
    let mut target: Option<adw::ToastOverlay> = None;
    for toplevel in gtk4::Window::list_toplevels() {
        let Some(window) = toplevel.downcast_ref::<gtk4::Window>() else {
            continue;
        };
        let overlay = unsafe {
            window
                .data::<adw::ToastOverlay>(TOAST_DATA_KEY)
                .map(|o| o.as_ref().clone())
        };
        let Some(overlay) = overlay else { continue };
        if window.is_active() {
            target = Some(overlay);
            break;
        }
        fallback.get_or_insert(overlay);
    }
    let Some(overlay) = target.or(fallback) else {
        return false;
    };
    let toast = adw::Toast::new(message);
    if let Some((label, run)) = action {
        toast.set_button_label(Some(label));
        toast.connect_button_clicked(move |_| run());
    }
    overlay.add_toast(toast);
    true
}

/// The window a tab is in, looked up each time it is asked for, so a dialog opened after the tab
/// moved to another window belongs to that window and not to the one it was built in.
#[derive(Clone)]
pub struct HostWindow(ReaderTab);

impl HostWindow {
    pub fn get(&self) -> gtk4::Window {
        self.0.host_window()
    }
}
