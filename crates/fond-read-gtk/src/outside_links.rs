//! Links inside a document that lead out of it. A document chooses both the words of a link
//! and where it goes, so before anything opens, the reader is shown the real address.

use gtk4::prelude::*;

/// Whether a document link may be offered at all: only web pages and email addresses, never a
/// local file, a program, or an address with spaces or control characters hidden in it.
pub fn is_openable(uri: &str) -> bool {
    let uri = uri.trim();
    let hidden = |c: char| {
        c.is_whitespace()
            || c.is_control()
            || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')
    };
    if uri.len() > 8192 || uri.chars().any(hidden) {
        return false;
    }
    let Some((scheme, rest)) = uri.split_once(':') else {
        return false;
    };
    match scheme.to_ascii_lowercase().as_str() {
        "http" | "https" => rest.starts_with("//") && rest.len() > 2,
        "mailto" => !rest.is_empty(),
        _ => false,
    }
}

/// How the address is shown: whole, unless it is very long.
fn shown(uri: &str) -> String {
    const MAX: usize = 300;
    if uri.chars().count() <= MAX {
        return uri.to_string();
    }
    let head: String = uri.chars().take(MAX).collect();
    format!("{head}\u{2026}")
}

/// Ask before opening a link found in a document, showing where it really goes. Nothing opens
/// if the address is not a web page or email address.
pub fn open_document_link(uri: &str) {
    let uri = uri.trim();
    if !is_openable(uri) {
        return;
    }
    let parent = gtk4::gio::Application::default()
        .and_downcast::<gtk4::Application>()
        .and_then(|a| a.active_window());
    let mailto = uri
        .get(..7)
        .is_some_and(|s| s.eq_ignore_ascii_case("mailto:"));
    let dialog = gtk4::AlertDialog::builder()
        .message(if mailto {
            "Write an email from this link?"
        } else {
            "Open this link in your browser?"
        })
        .detail(shown(uri))
        .buttons(["Cancel", "Open"])
        .cancel_button(0)
        .default_button(1)
        .modal(true)
        .build();
    let uri = uri.to_string();
    let launch_parent = parent.clone();
    dialog.choose(
        parent.as_ref(),
        gtk4::gio::Cancellable::NONE,
        move |answer| {
            if answer == Ok(1) {
                gtk4::UriLauncher::new(&uri).launch(
                    launch_parent.as_ref(),
                    gtk4::gio::Cancellable::NONE,
                    |_| {},
                );
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::is_openable;

    #[test]
    fn only_web_and_mail_links_may_open() {
        assert!(is_openable("https://example.org/a?b=c#d"));
        assert!(is_openable("HTTP://example.org"));
        assert!(is_openable("mailto:someone@example.org"));
        assert!(is_openable(" https://example.org/\n"));
        assert!(!is_openable("file:///home/me/.bashrc"));
        assert!(!is_openable("javascript:alert(1)"));
        assert!(!is_openable("smb://server/share"));
        assert!(!is_openable("https:example.org"));
        assert!(!is_openable("https://"));
        assert!(!is_openable("https://example.org/\u{202e}gpj.exe"));
        assert!(!is_openable("https://example.org/ x"));
        assert!(!is_openable("nothing"));
    }
}
