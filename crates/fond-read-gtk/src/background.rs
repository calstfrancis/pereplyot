//! Work that must not wait behind other work, and work that should give way to the reader.
//!
//! GIO's shared worker pool (`gio::spawn_blocking`) is first come, first served and also runs GTK's
//! own file jobs, so a pile of thumbnails or index jobs queued ahead of an open made the open wait
//! for all of them. Opens run on a thread of their own instead ([`on_own_thread`]). Background jobs
//! mark themselves ([`as_background`]) so each PDFium call they make waits while the reader is
//! waiting for PDFium (see `pdfium_lock`).

use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

thread_local! {
    static BACKGROUND: Cell<bool> = const { Cell::new(false) };
}

static FOREGROUND_WAITING: AtomicUsize = AtomicUsize::new(0);

/// Run `f` on a new thread and wait for it without blocking the GTK thread. `None` if it panicked.
pub async fn on_own_thread<T, F>(name: &str, f: F) -> Option<T>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    let (tx, rx) = futures_channel::oneshot::channel();
    let spawned = std::thread::Builder::new()
        .name(name.to_string())
        .spawn(move || {
            let _ = tx.send(f());
        });
    match spawned {
        Ok(_) => rx.await.ok(),
        Err(_) => None,
    }
}

/// Run `f` with this thread's PDFium calls marked as background work, then put the mark back.
pub fn as_background<T>(f: impl FnOnce() -> T) -> T {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            BACKGROUND.with(|b| b.set(self.0));
        }
    }
    let _restore = Restore(BACKGROUND.with(|b| b.replace(true)));
    f()
}

/// Mark every PDFium call this thread makes from now on as background work.
pub fn mark_thread_background() {
    BACKGROUND.with(|b| b.set(true));
}

/// Take `lock` for one PDFium call. A background thread first waits while any other thread is
/// waiting for it, so the reader waits for at most the one background call already running.
pub(crate) fn take(lock: &'static Mutex<()>) -> MutexGuard<'static, ()> {
    if BACKGROUND.with(Cell::get) {
        while FOREGROUND_WAITING.load(Ordering::Acquire) > 0 {
            std::thread::sleep(Duration::from_micros(500));
        }
        return lock.lock().unwrap_or_else(|e| e.into_inner());
    }
    if let Ok(guard) = lock.try_lock() {
        return guard;
    }
    FOREGROUND_WAITING.fetch_add(1, Ordering::AcqRel);
    let began = std::time::Instant::now();
    let guard = lock.lock().unwrap_or_else(|e| e.into_inner());
    FOREGROUND_WAITING.fetch_sub(1, Ordering::AcqRel);
    let waited = began.elapsed();
    if waited > Duration::from_millis(5) {
        crate::perf::mark(&format!(
            "pdfium wait on {} {:.0} ms",
            std::thread::current().name().unwrap_or("?"),
            waited.as_secs_f64() * 1000.0
        ));
    }
    guard
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_background_puts_the_mark_back() {
        assert!(!BACKGROUND.with(Cell::get));
        as_background(|| assert!(BACKGROUND.with(Cell::get)));
        assert!(!BACKGROUND.with(Cell::get));
    }

    #[test]
    fn a_background_call_gives_way_to_a_waiting_reader() {
        static LOCK: Mutex<()> = Mutex::new(());
        let held = take(&LOCK);
        let (tx, rx) = std::sync::mpsc::channel();
        let fg_tx = tx.clone();
        let fg = std::thread::spawn(move || {
            let _g = take(&LOCK);
            fg_tx.send("reader").unwrap();
        });
        while FOREGROUND_WAITING.load(Ordering::Acquire) == 0 {
            std::thread::yield_now();
        }
        let bg = std::thread::spawn(move || {
            mark_thread_background();
            let _g = take(&LOCK);
            tx.send("background").unwrap();
        });
        std::thread::sleep(Duration::from_millis(20));
        drop(held);
        fg.join().unwrap();
        bg.join().unwrap();
        assert_eq!(rx.recv().unwrap(), "reader");
        assert_eq!(rx.recv().unwrap(), "background");
    }

    #[test]
    fn on_own_thread_returns_the_result() {
        let ctx = glib::MainContext::new();
        let got = ctx.block_on(on_own_thread("test", || 6 * 7));
        assert_eq!(got, Some(42));
    }
}
