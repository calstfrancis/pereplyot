use super::*;

pub(super) struct WebViewSetupParts {
    pub(super) web_view: webkit6::WebView,
}

pub(super) fn build_web_view_setup(reader: &Rc<RefCell<EpubReaderState>>) -> WebViewSetupParts {
    let reader = reader.clone();
    let web_view = webkit6::WebView::new();
    web_view.set_vexpand(true);
    web_view.set_hexpand(true);
    // Scale text size only, not the page layout/images — "zoom" on a WebView otherwise
    // scales everything, which reads as zooming a picture rather than adjusting font size.
    if let Some(settings) = webkit6::prelude::WebViewExt::settings(&web_view) {
        settings.set_zoom_text_only(true);
        // Scripts inside the book never run; the reader's own highlight scripts still do
        // (they go through `evaluate_javascript`, not page markup).
        settings.set_enable_javascript_markup(false);
        settings.set_allow_file_access_from_file_urls(false);
        settings.set_allow_universal_access_from_file_urls(false);
    }
    // A book has no business on the network: images, stylesheets and frames it points at would
    // tell whoever hosts them that it was opened, and when. Everything for the web goes to a
    // proxy that is not there, so it fails fast and nothing leaves the machine; the book's own
    // files are read from disk and are not affected.
    if let Some(session) = webkit6::prelude::WebViewExt::network_session(&web_view) {
        let proxy = webkit6::NetworkProxySettings::new(Some("http://127.0.0.1:1"), &[]);
        session.set_proxy_settings(webkit6::NetworkProxyMode::Custom, Some(&proxy));
    }
    {
        let cache_root = reader.borrow().cache_dir.clone();
        web_view.connect_decide_policy(move |_view, decision, kind| {
            use webkit6::PolicyDecisionType;
            if kind != PolicyDecisionType::NavigationAction {
                return false;
            }
            let Some(nav) = decision.downcast_ref::<webkit6::NavigationPolicyDecision>() else {
                return false;
            };
            let uri = nav
                .navigation_action()
                .and_then(|a| a.request())
                .and_then(|r| r.uri())
                .map(|u| u.to_string())
                .unwrap_or_default();
            let local = gio::File::for_uri(&uri)
                .path()
                .is_some_and(|p| p.starts_with(&cache_root));
            if local {
                return false;
            }
            // Only a link the reader actually clicked opens anything outside: a frame, a
            // refresh or a redirect inside the book must not start the user's browser.
            let clicked = nav.navigation_action().is_some_and(|a| {
                a.navigation_type() == webkit6::NavigationType::LinkClicked && a.is_user_gesture()
            });
            if clicked {
                crate::outside_links::open_document_link(&uri);
            }
            decision.ignore();
            true
        });
    }
    start_book_filter();
    FILTER.with(|f| match &*f.borrow() {
        FilterState::Ready(filter) => attach_filter(&web_view, filter.as_ref()),
        _ => WAITING.with(|w| w.borrow_mut().push((web_view.downgrade(), None))),
    });
    WebViewSetupParts { web_view }
}

enum FilterState {
    Idle,
    Loading,
    Ready(Option<webkit6::UserContentFilter>),
}

thread_local! {
    static FILTER: RefCell<FilterState> = const { RefCell::new(FilterState::Idle) };
    /// Views made before the filter was ready, with the page each should show once it is.
    static WAITING: RefCell<Vec<(glib::WeakRef<webkit6::WebView>, Option<String>)>> =
        const { RefCell::new(Vec::new()) };
}

/// Escape everything a WebKit content-rule pattern treats as special.
fn pattern_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if "\\^$.*+?()[]{}|".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Content rules that let a book load only its own unpacked files (and pictures written inline
/// as data), and block everything else before it is requested: web addresses, so nothing goes
/// online, and any other file on the computer, such as a device that never stops reading.
pub(crate) fn book_filter_rules(books_root_uri: &str) -> String {
    let own = format!(
        "^{}/",
        pattern_literal(books_root_uri.trim_end_matches('/'))
    );
    let allow = |pattern: &str| {
        serde_json::json!({
            "trigger": {"url-filter": pattern},
            "action": {"type": "ignore-previous-rules"}
        })
    };
    serde_json::Value::Array(vec![
        serde_json::json!({"trigger": {"url-filter": ".*"}, "action": {"type": "block"}}),
        allow(&own),
        allow("^data:"),
        allow("^blob:"),
        allow("^about:"),
    ])
    .to_string()
}

fn books_root() -> std::path::PathBuf {
    glib::user_cache_dir().join("pereplyot").join("epub")
}

fn rules_id(rules: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in rules.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
    }
    format!("book-files-{h:016x}")
}

/// Load the compiled content rules, compiling and saving them the first time. Asynchronous,
/// so it is started as soon as a book begins to open.
pub(super) fn start_book_filter() {
    let idle = FILTER.with(|f| matches!(*f.borrow(), FilterState::Idle));
    if !idle {
        return;
    }
    FILTER.with(|f| *f.borrow_mut() = FilterState::Loading);
    let store_dir = glib::user_cache_dir()
        .join("pereplyot")
        .join("webkit-filters");
    let _ = std::fs::create_dir_all(&store_dir);
    let rules = book_filter_rules(&gio::File::for_path(books_root()).uri());
    let id = rules_id(&rules);
    let store = webkit6::UserContentFilterStore::new(&store_dir.to_string_lossy());
    let saver = store.clone();
    store.load(
        &id.clone(),
        gio::Cancellable::NONE,
        move |loaded| match loaded {
            Ok(filter) => finish_book_filter(Some(filter)),
            Err(_) => {
                let bytes = glib::Bytes::from_owned(rules.into_bytes());
                saver.save(&id, &bytes, gio::Cancellable::NONE, |saved| {
                    if let Err(e) = &saved {
                        eprintln!("pereplyot: EPUB content rules could not be compiled: {e}");
                    }
                    finish_book_filter(saved.ok());
                });
            }
        },
    );
}

fn finish_book_filter(filter: Option<webkit6::UserContentFilter>) {
    FILTER.with(|f| *f.borrow_mut() = FilterState::Ready(filter.clone()));
    let waiting = WAITING.with(|w| std::mem::take(&mut *w.borrow_mut()));
    for (view, pending) in waiting {
        if let Some(view) = view.upgrade() {
            attach_filter(&view, filter.as_ref());
            if let Some(uri) = pending {
                view.load_uri(&uri);
            }
        }
    }
}

fn attach_filter(view: &webkit6::WebView, filter: Option<&webkit6::UserContentFilter>) {
    if let (Some(filter), Some(ucm)) = (
        filter,
        webkit6::prelude::WebViewExt::user_content_manager(view),
    ) {
        ucm.add_filter(filter);
    }
}

/// Show one of the book's pages. Until the content rules are in place the page waits, so a
/// book never gets a moment without them.
pub(super) fn load_book_page(view: &webkit6::WebView, uri: &str) {
    let ready = FILTER.with(|f| matches!(*f.borrow(), FilterState::Ready(_)));
    if ready {
        view.load_uri(uri);
        return;
    }
    let queued = WAITING.with(|w| {
        let mut w = w.borrow_mut();
        match w
            .iter_mut()
            .find(|(v, _)| v.upgrade().as_ref() == Some(view))
        {
            Some((_, pending)) => {
                *pending = Some(uri.to_string());
                true
            }
            None => false,
        }
    });
    if !queued {
        view.load_uri(uri);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_rules_allow_only_the_books_own_folder() {
        let rules = super::book_filter_rules("file:///home/a%20b/.cache/pereplyot/epub");
        let v: serde_json::Value = serde_json::from_str(&rules).unwrap();
        let list = v.as_array().unwrap();
        assert_eq!(list[0]["action"]["type"], "block");
        assert_eq!(list[0]["trigger"]["url-filter"], ".*");
        assert_eq!(
            list[1]["trigger"]["url-filter"],
            "^file:///home/a%20b/\\.cache/pereplyot/epub/"
        );
        assert!(list[1..]
            .iter()
            .all(|r| r["action"]["type"] == "ignore-previous-rules"));
        assert_eq!(
            super::pattern_literal("a.b(c)*+?$"),
            "a\\.b\\(c\\)\\*\\+\\?\\$"
        );
    }
}
