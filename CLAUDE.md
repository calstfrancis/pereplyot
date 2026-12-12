# Pereplyot — Claude Instructions

Pereplyot follows the same house style and release conventions as the wider suite (see
`~/Projects/CLAUDE.md`, the repo root above this one, for dev-build/release workflow,
versioning, and flatpak publishing) — it is not a Fond suite member (Fond = zerkalo,
kartoteka, skrizhal, Gost), the same relationship Iskra and Rubric have to the house style.
This file only covers what's Pereplyot-specific.

## What this app is

A standalone PDF/EPUB reader built around `crates/fond-read-gtk`. Kartoteka and Sputnik
don't link it; they launch this app with command-line flags (see `README.md`), so those
flags are a cross-app interface — keep them backward-compatible. Pereplyot
has no library/vault — it opens whatever file it's given and stores annotations/progress
locally, keyed by content hash, under `~/.local/share/pereplyot/` (`src/reader_host.rs`,
`LocalReaderHost`). See `README.md` for the fuller relationship to Kartoteka/Sputnik and
Kartoteka's own `docs/READER-EXTRACTION.md` for the `ReaderHost` boundary this all rests on.

## Build and release rules

- **Never build or release unless Cal explicitly says to.** Code changes alone do not
  trigger a build.
- Saying "prep a dev build for pereplyot" triggers a build. Saying "release pereplyot"
  triggers a release. Nothing else does.
- `pereplyot-ui-gtk/Cargo.toml`'s `version` is the sole source of truth (single crate, no
  separate CLI crate — see root `CLAUDE.md`'s Version files table).
- `fond-doc` and `fond-annot` come from `calstfrancis/fond-core` (pinned by rev); `fond-bib`, for vault mode only, still comes from Kartoteka and re-exports the same `fond-annot` types — keep both on one `fond-annot` rev. `fond-read-gtk` must not depend on `fond-bib`.
- Whenever `Cargo.lock` changes — most likely a bump of the `fond-bib`/`fond-doc` pinned
  Kartoteka tag, since `fond-read-gtk` itself is a local workspace member — regenerate
  `packaging/cargo-sources.json` per the root `CLAUDE.md`'s vendored-dependency rule (same
  recipe as Zerkalo/Kartoteka/Sputnik).
- CI-published flatpak flow: pushing the release commit (the version bump) to main is the
  release. `release-flatpak.yml` tags that commit `vX.Y.Z` itself when the tag doesn't exist
  yet, waits for CI, then builds and publishes. Pushing the tag by hand (`publish-flatpak.sh`)
  still works. So only bump the version on main when Cal has said to release.

## Code style

- No comments unless the WHY is non-obvious. No multi-line docstrings or comment blocks.
- No trailing summaries at the end of responses — the user can read the diff.

## Architecture

- Raw gtk4-rs/libadwaita (0.11 / 0.9, `v4_10`/`v1_4` features), matching `fond-read-gtk`'s
  own pins exactly — this has to stay version-aligned with the reader crate, not with
  whatever the rest of the suite happens to be on.
- Deliberately minimal chrome: a small hand-built popover hamburger (`src/ui/menu.rs`) —
  scale-justified (few items), not a house-style opt-out in general. Still keeps the System/Light/Dark theme toggle and the
  `CHANGELOG.md`-backed changelog viewer the house standard expects everywhere.
- The launcher window (`src/ui/window.rs`) never toggles into "reader mode" itself —
  `fond_read_gtk::pdf::show_pdf_reader`/`epub::show_epub_reader` open their own shared
  tab-host window (`fond_read_gtk::reader_host`), so the launcher just stays open behind it
  as a start page / recents list.
- Every entry point that can hand Pereplyot a file (Open button, drag-and-drop, a CLI/"Open
  With" argument) funnels through the single `ui::window::open_path` — don't duplicate the
  hash/title-sniffing/reader-dispatch logic at a new call site.

- Persistence goes through `fond_read_gtk::fsutil` (atomic write + `.bak`, corrupt files set
  aside) and `store::SidecarSync` (three-way merge by annotation id against what it last read;
  a host must hand `Saved::merged` back from `save_annotations`, or the next save drops outside
  changes). Earlier versions: `fond_read_gtk::versions`; off-machine backup: `src/backup.rs`
  (restore only ever adds). Don't `fs::write` user data directly. New user data under the data
  dir must be added to `backup.rs`'s `DIRS`/`FILES`, or it isn't backed up.
- Export (`export.rs`) is pure string rendering plus one dialog; Typst output is the house
  format. Its escaping has tests, and Typst output has been compiled against a real
  bibliography — keep it compiling.
- The PDF Text view (`pdf_text.rs`) is the accessible/keyboard path; navigation funnels through
  `scroll_continuous_to_page` precisely so the text view can take it over.
- Headless checking: Xvfb + `PDFIUM_LIB_PATH` (any libpdfium.so) + xdotool is enough to
  drive the real app; set `XDG_DATA_HOME`/`XDG_CONFIG_HOME`/`XDG_CACHE_HOME` to a scratch dir.

## Release machinery

- `RELEASE_NAME` lives in `pereplyot-ui-gtk/src/ui/welcome.rs`, next to the What's New bullet list
  (`NEW`): bump both at release time, with the CHANGELOG heading and the metainfo entry.
  `./release-preflight.sh` cross-checks all of it (run after the commit and tag, before publishing).
- `./capture-screenshots.sh` refreshes `screenshots/` from a fictional document in a throwaway
  profile (needs `cargo build --release`); it copies the WebP/PNG into the website repo if present.
- The smoke harness sets `PEREPLYOT_NO_WELCOME=1` so the Welcome window does not cover the UI.
- Reader chrome must stay narrow: the PDF reader's status bar and header sit right at the 1000 px
  default window width, and widening them shifts every coordinate in `tests/smoke/run.sh`.
