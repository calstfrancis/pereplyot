# Pereplyot — UI clarity and accessibility plan

Written 2026-12-09, against v0.30.1 "Plain Stitch". Decisions D1–D5 settled 2026-12-09: Cal took
every recommendation. Phase 1 started 2026-12-09.

Goal: one obvious place for each kind of control, settings that live in a settings window, and a
citation hand-off (Kartoteka or any other manager) you can see without opening a menu. The
highlight system — the `A 1 2 3 4` palette, the mark-style dropdown, named colours, textures — stays
exactly as it is. It is the model the rest of the chrome should follow: always visible, labelled,
one click.

## 1. What is there now

### Reader window (PDF), left to right, at the 1000 px default

| Where | Controls |
|---|---|
| Header start | Contents sidebar · Undo · Redo |
| Header title | Document title (not clickable) |
| Header end | Two-page · Continuous · palette `A 1 2 3 4` · mark style ▾ · **⋮ More** · Notes list · Fullscreen · Maximize · **≡ Main menu** |
| Tab bar | Home (grid) · tabs |
| Status bar | ‹ page › · (1 of 4) · ★ bookmark · Search · ↑ ↓ · **Reading** · Notebook (icon) · Rotate · Invert · Fit width · Fit page · − · + · v0.30.1 |
| Right panel | Notebook: title ▾ · **⋮** |
| Left panel tabs | Outline · Thumbnails · **More** |

### Problems found

1. **Three "more" things side by side.** `⋮ More` (this document) sits next to `≡` (the app), and
   the left sidebar has a tab literally called "More" (references, index, figures). Nothing tells
   you which holds what; "Export notes…" is under ⋮, "Backup and sync…" under ≡.
2. **Add to Kartoteka is the last row of ⋮ More**, below a separator, and only appears when the
   popover opens (`fond-read-gtk/src/lib.rs::add_handoff_rows`). It is shown even when Kartoteka
   isn't installed — the click then toasts "Kartoteka is not installed here". There is no path at
   all for Zotero, JabRef, Mendeley or a plain `.bib`.
3. **Document details are reachable only from Ctrl+K** (`pdf/command_palette.rs`, "Document
   details…"). "Copy as footnote" needs them, and when they're missing the toast says *"Add the
   document's details first (Ctrl+K, Document details)"* (`pdf/selection.rs:487`) — the app is
   telling the user its own UI can't be found.
4. **App-wide settings are scattered across five places, one of them a text file:**
   - Theme, Textures, Resurface, Highlight labels, OCR languages, Markdown folder → ≡ menu rows
     (Textures and Resurface are "(on/off)" rows that never show which state they're in);
   - Citation style and "Never go online" → inside the **per-document** Details dialog
     (`ui/details.rs:187, 353`) though they are global;
   - Review on/off → inside the Review window;
   - Backup folder → the Backup window;
   - Look-up sites → `config.json` only.
5. **Layouts are hidden too.** Read / Study / Synthesise (`posture.rs`) only exist in Ctrl+K, while
   the three panes they control are toggled from three different spots: Contents at header start,
   Notes at header end, Notebook in the status bar.
6. **Page layout is split.** Two-page and Continuous are two mutually exclusive icon toggles in the
   header; Reading (the third layout) is in the status bar; Split view is in ⋮.
7. **Icon collisions and duplicates.** Fit width uses `view-fullscreen-symbolic`, the same icon as
   the header's Fullscreen button (`pdf/tool_buttons.rs:29`). Rotate's icon reads as Redo. Invert's
   moon reads as "dark theme". The header Maximize button duplicates the window's own control.
8. **EPUB is a different app.** Its header has a mark-mode dropdown + Apply button instead of the
   palette, text size lives in its ⋮, and its ⋮ holds different rows (`epub/header.rs`).
9. **Accessibility gaps.** ~71 icon-only buttons, 30 explicit accessible labels (tooltips are not
   names to a screen reader in GTK 4.10). No keyboard-shortcuts window — shortcuts are only
   discoverable through Ctrl+K and tooltips. Status toggles rest at 70 % opacity; at caption size
   that is likely under 4.5:1 in light mode (to be measured).

## 2. Principles

- **One menu.** A single ≡ per window. Its top section is about *this document*, the rest about the
  app. Panel-local menus (the notebook's ⋮, the notes "Tags" button) stay: their scope is obvious
  from where they sit.
- **Settings live in Preferences.** A menu row is an action, never a hidden switch. Per-document
  things go in Document details; everything app-wide goes in one Preferences window.
- **Name what you can, icon what you must.** House status-bar style: the label is the function's
  name, bold when on. Icons only where the glyph is unambiguous (‹ › ★ − +).
- **Frequent things visible, rare things one level down.** Highlighting, page, search, citing,
  the panes: visible. Rotate, invert, split, fit modes, numbering: in View or ≡.
- **Same chrome for PDF and EPUB.**
- **Hard limits:** header and status bar must still fit the 1000 px default (smoke-test
  coordinates depend on it — CLAUDE.md); Kartoteka/Sputnik's CLI flags are untouched; the palette
  and mark styles are untouched.

## 3. Target layout

```
Header:  [☰ Contents] [↶] [↷]   Example Monograph ▾   [View ▾] [A 1 2 3 4] [Highlight ▾] [≡]
Status:  ‹ [11] (1 of 4) › ★  [Search this…] ↑ ↓   Cite · Reading · Notes · Notebook   − 100% +  v0.30.1
```

- **Title ▾** — clicking the title opens Document details (the most natural place to look for
  "what is this document").
- **View ▾** (labelled menu button) — Page layout: Single page / Continuous / Two pages / Reading
  (radio; Reading is also in the status bar, see D5);
  Fit width / Fit page / Actual size; Rotate; Invert colours; Split side by side / top and bottom;
  Fullscreen (F11); Layout: Read / Study / Synthesise.
- **≡** — *This document:* Add note on this page… · Set page numbering… · Document details… ·
  Export notes… · Save a copy with annotations… · Add to Library · Open in a new window ·
  *App:* Open… · Preferences… · Matrix & annotated bibliography… · Review… · Backup and sync… ·
  Earlier versions of notes… · Keyboard shortcuts · What's new · About.
- **Status bar named toggles** — `Reading · Notes · Notebook`, bold when on, plus `Cite`.
- **Zoom** — `− 100% +`, the percentage a button opening fit/actual choices.
- Removed from the header: Two-page, Continuous, ⋮ More, Notes list, Fullscreen, Maximize.
  Removed from the status bar: Rotate, Invert, Fit width, Fit page, the Notebook icon.
- Left sidebar tab "More" → **References**.

Width: the header loses six icon buttons (~200 px) and gains one labelled button; the status bar
loses five icons (~170 px) and gains Cite, Notes, a wider Notebook label and the zoom percentage.
Both should end narrower than today — measured in Phase 0 and checked every phase.

### The Cite button

A named status-bar button whose popover is the single home for everything bibliographic:

```
┌ Example Monograph (fictional) ─────────────┐
│ A. Author · 2019 · Example University Press │   ← or "No details yet"  [Add details…]
├────────────────────────────────────────────┤
│ [ Add to Kartoteka ]          (suggested)   │   ← "In Kartoteka as @author2019" when it is
│ Copy footnote        Copy reference         │
│ Copy BibTeX          Save .bib / .ris…      │
│ Edit details…                               │
└────────────────────────────────────────────┘
```

- **Kartoteka present** (activatable on the session bus — the manifest already has
  `--talk-name=io.github.calstfrancis.Kartoteka`): "Add to Kartoteka" is the suggested action. Not
  present: the row reads "Kartoteka isn't installed" with a one-line hint, instead of a button that
  fails.
- **Any other manager**: "Copy BibTeX" and "Save .bib / .ris…" write the record (and, for Save, can
  sit beside the PDF) — Zotero, JabRef and Mendeley all import both. Needs a BibTeX and RIS writer
  for `pereplyot_core::record::Record` (Kartoteka's `fond-bib` only parses these formats).
- **Already in a library** (citation key set, e.g. launched from Kartoteka with `--key=`): the top
  row shows the key; the copy rows still work.
- The button's label stays "Cite"; when Kartoteka is the obvious next step its tooltip says so and
  the popover leads with it. Keyboard: Ctrl+Shift+C.
- The "Add the document's details first (Ctrl+K…)" toast becomes a toast with an **Add details**
  button.
- The same "Add to Kartoteka" / "Copy BibTeX" rows go on History and Library card right-click
  menus in the start window.

### Preferences window

`adw::PreferencesWindow` (libadwaita 1.4 — `PreferencesDialog` is 1.5, past our pin),
`ui/preferences.rs`, opened from ≡ and Ctrl+, in both windows.

| Page | Rows |
|---|---|
| Appearance | Theme (System / Light / Dark) · Textures on highlights (switch) · Colour names (four entry rows with the swatch — the existing highlight-labels editor, moved in) |
| Reading | Resurface highlights (switch) · Spaced review of `#remember` (switch) · OCR languages |
| Citations | Citation style · Never go online (switch) · Look-up sites (list with add / remove — today `config.json` only) |
| Files | Markdown notes folder · Backup and sync… (opens the existing window) |

Document details keeps only per-document fields, with a row "Citation style: SBL — change in
Preferences" that opens the Citations page.

## 4. Phases

Each phase: update `tests/smoke/run.sh` coordinates in the same commit, add to CHANGELOG
`[Unreleased]`, update README if user-facing, keep `cargo test` and the smoke run green.

### Phase 0 — Baseline (no user-visible change)
- Light + dark screenshots of the reader in every chrome state (each pane combination, Reading,
  EPUB) from the Xvfb harness, kept under `tests/smoke/baseline/` for before/after review.
- Dump natural widths of the header and status bar at 1000 px (a `PEREPLYOT_CHROME_WIDTHS=1` debug
  print) so every later phase can show it didn't grow.
- Measure the 70 %-opacity status-toggle contrast in both themes.

### Phase 1 — Quick wins (patch release) — code done 2026-12-09, uncommitted
- Adwaita has no fit-width icon, so Fit width and Fit page became one `zoom-fit-best` menu button
  (`pdf/tool_buttons.rs`); the two plain buttons stay, unparented, as what Ctrl+0 and Ctrl+K press.
  Phase 5 turns that menu button's face into the zoom percentage. Rotate keeps
  `object-rotate-right` (distinct enough from Redo, and it moves into View in Phase 5); page colours
  (normal/dark/sepia) now shows `display-brightness`, not the moon.
- Header Maximize button dropped (`reader_host.rs`).
- Sidebar tab "More" → "References".
- "Resurface highlights" / "Textures on highlights" rows show On/Off, bold when on, refreshed on
  each menu open (`ui/menu.rs::switch_row`) until Phase 2 moves them.
- Citing without details: the toast has an **Add details** button, and the selection menus (PDF and
  EPUB) show "Add details to cite…" where the copy rows would be (`lib.rs::details_runner`).
- "Add to Kartoteka…" hidden once a probe finds Kartoteka neither on the session bus (running or
  activatable) nor on the PATH (`kartoteka.rs::probe`, re-run each time the menu opens).

### Phase 2 — Preferences window — code done 2026-12-10, uncommitted
- `ui/preferences.rs`: `adw::PreferencesWindow` with Appearance / Reading / Citations / Files pages,
  opened by `win.preferences` (≡, Ctrl+,, Ctrl+K) and, on a given page, by the old
  `win.highlight-labels` / `win.ocr-languages` / `win.markdown-notes` actions. `config.rs` unchanged
  on disk; every change goes through `widgets.config` so a later save can't restore an old value.
- `highlight_labels.rs`, `ocr_languages.rs`, `markdown_notes.rs` now build groups, not windows.
  "Write all now" runs `write_all_markdown` on a worker thread.
- Review is a row that opens the Review window, not a switch: turning review off there also forgets
  every schedule (`review_store::forget_all`), which a Preferences switch must not do silently.
- Citations: style (searchable), *Never look details up online* (same meaning as before: it hides
  Details' Look up, nothing else), look-up sites (add / remove / restore; `valid_site` has a test).
- Details: style row with Change… (opens Preferences over Details); preview and the online group
  follow the config when Details becomes active again.
- ≡ menu is actions only, with dim shortcut labels. Smoke case `preferences` added.

### Phase 3 — Cite button and the citation hand-off
- `pereplyot-core`: `Record::to_bibtex()` / `to_ris()` with escaping tests (braces, accents,
  `&`, multiple authors, missing year), and a round-trip test through Kartoteka's own parsers
  (dev-dependency on `fond-bib`, already in the lock for vault mode).
- `ReaderHost`: replace `kartoteka_handoff()` with one `citation_panel()` hook returning the state
  above (record summary, key, Kartoteka available/present, actions), so `fond-read-gtk` builds the
  popover and Pereplyot supplies the data. Kartoteka detection via
  `org.freedesktop.DBus.ListActivatableNames`, cached per session, off the main thread.
- Cite button in the PDF and EPUB status bars; Ctrl+Shift+C; clicking the header title opens
  Document details.
- History/Library card menus gain the same rows.

**Code done 2026-12-10.** As planned, with these differences:
- The writers are `crates/pereplyot-core/src/record/formats.rs`. The round-trip tests are in
  `pereplyot-ui-gtk/src/bib_export.rs`, which already links `fond-bib`, so `Cargo.lock` is unchanged.
  `doi` and `eprint` are written without TeX escaping, because BibLaTeX reads them verbatim (the
  round trip caught a `\_` coming back). `fond-bib`'s RIS reader has no key tag, so the `ID` line is
  only for other managers.
- The hook is `ReaderHost::citation() -> Option<Citation>`, with `LibraryState`
  (`Unknown` / `In` / `Add` / `Missing`). The popover is `fond-read-gtk/src/cite_button.rs`, rebuilt
  each time it opens. Vault mode shows "In Kartoteka"; Sputnik's host shows the button only when the
  document has a record or a key.
- Ctrl+Shift+C goes through the host window's per-tab key routing, not a shortcut controller on the
  tab, because focus is often outside the tab (the PDF canvas doesn't take it).
- The ⋮ More menu keeps "Add to Library" only; "Add to Kartoteka" is the Cite button's.
- Title click is PDF only: the EPUB's title slot holds its chapter navigation.
- History rows have no context menu to extend, so only the Library card menu gained rows
  (*Copy BibTeX*, *Add to Kartoteka*).
- "Cited as @key" shows only a key that is stored. The BibTeX entry still needs a key, so it uses
  the generated one when there isn't a stored key.

### Phase 4 — One menu
- Delete ⋮ More from PDF (`pdf/header_buttons.rs`) and EPUB (`epub/header.rs`).
- Seam: a tab registers its document rows with `reader_host::set_tab_header` alongside its header
  boxes; the host ≡ popover, on show, rebuilds its top section from the selected tab (the same
  pattern `add_handoff_rows` already uses on `connect_show`). The start window's ≡ shows only the
  app section.
- Add a "Keyboard shortcuts" row (Phase 6 builds the window).

**Code done 2026-12-10.** `reader_host::set_tab_menu(tab, fill)` stores a fill closure
on the tab page; the host builds the ≡ button itself (`main_menu`) around the app's popover
(`set_host_menu` now takes a `Popover`) and, on show, refills a *This document* section from the
selected tab. `fond_read_gtk::set_document_menu` is the shared fill: the reader's rows, then
Document details, Add to Library (while offered), Open in a new window. `add_handoff_rows` is gone.
Split view and EPUB text size sit in *This document* until Phase 5 moves them to View. No
"Keyboard shortcuts" row yet: a row with nothing behind it would be worse than none; Phase 7 adds
it with the window.

### Phase 5 — View menu and named pane toggles
- `View ▾` menu button as specified. Keep `continuous_toggle` / `two_page_toggle` as unparented
  model widgets driven by the radio rows, so every existing `is_active()` call site keeps meaning
  what it does today (the reason they're toggles now).
- Status bar: `Notes` and `Notebook` become named toggles beside `Reading`; Notes leaves the header.
- Zoom percentage button replaces Fit width / Fit page.
- Postures appear in View; Ctrl+K keeps them too.

**Code done 2026-12-10, PDF only (the EPUB is Phase 6).** `pdf/view_menu.rs` builds
the menu afresh on each open: Page layout radios driving the unparented `continuous_toggle` /
`two_page_toggle` / `text_toggle`; Zoom (fit width, fit page); Page colours radios
(`typography::shared().theme`, replacing the cycling sun button); Rotate (greyed, with the reason
as its tooltip, outside single page); Panels as plain words ("Just the page", "Page and notes",
"Page, notes and notebook"; the posture names stay in Ctrl+K); split view (moved out of ≡); and
Fullscreen via the now-public `reader_host::toggle_fullscreen`. `named_toggle()` in `lib.rs` makes
Reading, Notes and Notebook bold-when-on named toggles; the zoom percentage is a `MenuButton`
whose label `request_zoom` updates. To fit 1000 px, named status-bar buttons get a
`status-name` class with 6 px side padding, and the percentage drops its arrow. "Actual size"
became "100%": zoom 1.0 is the reader's 820 px base width, not the page's printed size, so
"actual size" would be untrue. The header's Fullscreen button stays until Phase 6, since the EPUB
has no View menu yet.
Smoke: split goes through View (515,27 → row 502,631); Notes is clicked in the status bar
(638,791); the EPUB clicks moved for Phase 4's removed ⋮ (page label region 510–555, Export via ≡
1292,28 → 1235,177, the Notebook toggle at 166,791, which a stale 115 had been missing while still
passing by accident). Full run: all passed.

### Phase 6 — EPUB parity
- EPUB gets the same header, View menu (text size moves there), status bar and Cite button.
- EPUB marking switches to the PDF's palette (`A 1 2 3 4` + style), replacing its mode dropdown +
  Apply (D4).

**Code done 2026-12-10.** The generic View rows (page colours, panels, fullscreen,
the rebuild-on-open menu button) moved to the crate-level `view_menu.rs`; `pdf/view_menu.rs` and
the new `epub/view_menu.rs` add their own layout rows. EPUB marking: `palette_widget(true, …)` plus a
style drop-down of the first three kinds (insensitive on **A**); `install_selection_popover`, after
its existing empty-selection check, marks at once when a colour is chosen and otherwise shows the
popover as before, so a plain click (a link, a note reference) never marks or toasts. Keys 1–4
call `EpubUi::mark_selection` (`apply_mark` already says "Select some text first" when there is
none), which replaces Apply as the keyboard route. Status bar: Cite, Pages, Notes, Notebook (named
toggles, Pages too), Aa. The moon `tone_button` is unused now (View → Page colours), and the host's
Fullscreen button is gone from both readers.

### Phase 7 — Accessibility pass
- Every icon-only button gets `accessible::Property::Label`; a unit test walks the built reader
  and fails on any unnamed `Button`/`ToggleButton`/`MenuButton`.
- Named toggles expose `AccessibleTristate::Pressed` (house style already asks for it — check all).
- Keyboard shortcuts window generated from the same table Ctrl+K uses (one source, no drift);
  Ctrl+? opens it.
- F6 cycles focus: sidebar → page → notes → notebook → status bar.
- Raise the resting status-toggle opacity if Phase 0 measured it under 4.5:1.
- An Orca walk-through of open → highlight → cite → export, findings fixed or listed in
  `OPEN-ITEMS.md`.

**Code done 2026-12-10.** `shortcuts.rs` is the one table: named constants the Ctrl+K
palettes use for their hints, `SECTIONS` the Keyboard shortcuts window lists (adw rows, the keys as
text, PDF/EPUB noted), with unit tests that no key means two things in one reader. Ctrl+? in the
reader host and as `win.shortcuts` in the start window; a ≡ row and a Ctrl+K command. F6:
`reader_host::set_tab_focus_regions` (a closure, since panes come and go), cycled by the host's key
handler with the header last; a focusable region takes focus itself, others their first child, and
the PDF page views are made focusable so focus does not scroll into the page. GTK 4.14+ gives a
ScrolledWindow the generic role, which cannot be named, so the panes F6 lands on are built by
`named_pane` with the group role. Accessible names: eight icon buttons were unnamed (note rows,
pins, notebook cards, connections, the start window's Open and history Add); a new smoke case
`a11y` asks AT-SPI (its own bus inside the app's D-Bus session, `tests/smoke/a11y_names.py`) for
showing buttons with no name, in the start window, PDF and EPUB with all panels. GtkToggleButton
already reports Pressed itself, so the named toggles needed nothing. Contrast: the named toggles
are full opacity; the start window's 0.6-opacity subtitles measured 3.7:1 in light mode and went to
0.75 (5.7:1). A live Orca walk-through is listed in `OPEN-ITEMS.md` §4.

### Phase 8 — Docs and release
- README's feature tour and screenshots match the new layout; `capture-screenshots.sh` rerun.
- Welcome / What's New bullets explain where things went ("Settings are in Preferences; citing
  is the Cite button").
- Minor version bump (new capability: Preferences, Cite, BibTeX/RIS).

**Docs done 2026-12-10 (uncommitted).** README: a "Finding your way" section (header, status bar,
Preferences, keys) and the latest-release line corrected to 0.30.1. Welcome: `NEW` rewritten as
where things went (Cite, Preferences, one menu and View, EPUB marking, keys) and a "Press Cite" line
in *Try this*; `RELEASE_NAME` stays "Plain Stitch" until the release names it. `capture-screenshots.sh`
had been clicking the old header since 0.17 (its shot showed neither the notes list nor any quote):
it now opens Notes from the status bar and adds two highlights to the Notebook, and was rerun with
`WEBSITE_DIR` unset, so the website repo is untouched until the release copies them. **Left for
"release pereplyot":** the minor version bump (0.31.0), release name, metainfo entry, `RELEASE.md`,
and the website copy of the screenshots.

Phases 1–3 deliver the biggest visible improvement and can ship on their own; 4–6 are the
restructuring; 7 can run alongside any of them.

## 5. Decisions (settled 2026-12-09 — all as recommended)

- **D1 — Where Cite lives.** Recommended: a named status-bar button (house style, beside Reading /
  Notes / Notebook). Alternatives: a header button next to the palette, or a fourth side panel
  ("Source") showing the record permanently.
- **D2 — Other citation managers.** Recommended: BibTeX/RIS copy and save, which every manager
  imports. Not recommended now: talking to Zotero's local connector port directly — undocumented
  for third parties and it would need network permission in the sandbox.
- **D3 — Header Maximize button.** Recommended: remove (the window controls already maximize).
- **D4 — EPUB marking.** Settled: EPUB switches to the PDF's palette and mark style (Phase 6).
- **D5 — Reading in two places.** Recommended: Reading stays a status-bar toggle *and* appears in
  View's layout radio, since it's the most-used layout switch.
