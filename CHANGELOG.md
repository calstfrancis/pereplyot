# Changelog

## [0.32.0] "Safe Pages" — 2027-01-02 — Safer with PDFs and EPUBs from anywhere

### Security

- **Links in documents show where they go.** Clicking a web or email link in a PDF or EPUB now shows its full address and asks before your browser or mail app opens it. Links to files, programs or any other kind of address still never open, and neither do addresses that hide invisible or right-to-left characters.
- **An EPUB can only load its own files.** A book could point a picture at any file on your computer, even one that never stops reading and would hang the reader. Now everything but the book's own files, and pictures written into its pages, is blocked before it is asked for, along with anything on the web as before.
- **Unpacking an EPUB keeps to its own folder.** Only plain files are unpacked; links inside a book, which could point the reader at other files, are left out, and the 4 GB limit now counts what is actually written, since a zip can understate its size. Books unpacked by earlier versions are checked once for links.
- **Covers are read without unpacking the book.** The Library reads an EPUB's cover straight from the file, and only decodes a PNG, JPEG, GIF or WebP whose size is sensible. Covers of new books also appear a little sooner.
- **Pages of absurd shape can't use up memory.** A page drawn at normal width is capped at 64 megapixels, and Library thumbnails at four times their width.
- **PDFium 162.** The bundled PDF engine moves from 152 to 162, with the security fixes made since. As before, it is built without JavaScript or XFA forms, so scripts in a PDF never run.

## [0.31.5] "Close to Home" — 2026-12-31 — No more waiting on a synced data folder

### Fixed

- **Start-up no longer waits on a synced or network data folder.** With the data kept in a sync folder on a network mount (such as rclone with pCloud), the start page read every Library card's reading progress before it appeared, one network trip each: about 8 seconds with 100 documents. The cards now show at once and fill in their progress a moment later (0.25 s on the same folder).
- **Opening and reading don't freeze on saves.** Saves of settings, reading position, bookmarks, History and the rest now happen on a background thread, and what was read before is kept in memory until the file changes. On a slow folder, opening went from 2.6 s to 1.6 s and the longest freeze from 2.5 s to 0.6 s. Anything still being saved is written before Pereplyot closes.
- **Moving notes in or out of a sync folder says it's working.** Backup and sync shows "Copying your notes…" until the copy is done and Pereplyot restarts.

## [0.31.4] "Within Reach" — 2026-12-29 — Page colours back on the status bar

### Fixed

- **The page-colours button is back in the PDF reader's status bar**, just left of *Reading*, where it was before 0.31.0. One click goes Normal, Dark, Sepia, and its tooltip names the colours now showing. View → Page colours still works. The status bar's gaps are 4 px instead of 6, so it still fits a 1000 px window.

## [0.31.3] "Swift Leaf" — 2026-12-19 — Documents open at once, even with a big Library

### Fixed

- **Opening a document no longer waits behind the Library's cover pictures.** Opening ran on the same shared worker queue as cover-making, so it waited until every cover still being made was done: with 204 documents, 1.5 s before anything happened. Opening now has a thread of its own and takes about 0.16 s.
- **The start page shows sooner.** Cover pictures are loaded off the window and shown as they arrive, instead of every one being read before the window appears (with 204 documents, ready in about 0.4 s instead of 1.1 s). Covers are made one at a time on their own thread and drawn straight from the file, so a big scan is no longer read whole for its cover.
- **Background work gives way to the reader.** Search indexing, cover-making and reading the text of scans pause their next step while the document in front of you is waiting for the PDF engine.

## [0.31.2] "Kept Pages" — 2026-12-15 — Changes from your other computer kept, and failed saves said out loud

### Fixed

- **The Library keeps what another computer added.** Each change reads `library.json` again before saving and adds or removes only what you changed here; a Library conflict copy left by a sync client is merged instead of set aside, and the Library refreshes when the window comes to the front.
- **A notebook is never written over by an older copy.** A notebook that changed on another computer while it was open here reloads, keeping your place; when both computers changed it, the other version is kept as a notebook of its own, named "(other computer)". Notebook conflict copies from a sync client are kept the same way.
- **Failed saves say so.** Settings, reading position, bookmarks, the History list, citation details, the review schedule, the synthesis matrix, vault notes and notebook shelves now show what couldn't be saved and why (no space, no permission, read-only), instead of failing silently.
- **Very tall pages no longer freeze the window.** Pages are drawn in pieces when they are tall as well as wide, with a small backdrop, so a long scroll or poster takes tens of milliseconds to draw instead of over a second and a few megabytes instead of hundreds. Text recognition lowers its resolution for such pages.
- Connections re-read their file before each change, so one made on another computer isn't lost.
- CI installs Typst and fails if the Typst tests can't run, instead of skipping them.

## [0.31.1] "Mended Joint" — 2026-12-12 — Faster with scans, and notes that stay safe

### Fixed

- **Opening a scan no longer slows everything down.** Reading the text of a scanned book in the background used every core with a system-installed Tesseract; it now uses one, at low priority, and the page in view is still read first. With a scan open, a second book opens in about 250 ms instead of 420.
- **Opening from Kartoteka or Sputnik reads the file once,** not twice, before the window responds. The document's title is read off the window, and the Notes tab searches without pausing the window on every key.
- **"Start fresh" on "This file has changed"** opens the reader instead of asking again, and both notes questions keep a search, an annotation or a page the opening asked for.
- **A notes file recovered from its backup copy is written back,** so it survives the next open. Before, the next open found nothing and the good backup was soon replaced.
- **A notes file that can't be read for a moment** (a sync client holding it, a network drive) is left where it is, not set aside as damaged.
- **Searching a whole EPUB no longer crashes** on text such as Turkish İ or German ẞ.
- **Joining a sync folder keeps the other computer's newer files.** Copies made while joining looked brand new and won every merge.
- **Review cards stay** when a document's notes can't be read just then.
- **Restore brings back** references, layers, matrices and review cards, and two backups made in the same second (when the clocks go back) both stay.
- **Your own copies of exported Markdown notes are left alone;** only a file written under the document's earlier title is removed.
- **A notebook whose preamble end line was deleted** keeps its writing.
- Colours or names with accents in a hand-edited notes file no longer crash the reader; linked files are backed up; layers whose names differ only in punctuation no longer overwrite each other; a document whose text couldn't be read is tried again for search.
- Decrypted copies of password-protected PDFs are cleared when Pereplyot starts; EPUB covers and the search index check a book's unpacked size as the reader does.
- A link that can't be opened now says so in the window, not only in a terminal; `--vault=`, `--annotations-file=` and `--progress-file=` resolve against the folder the command was run in.

## [0.31.0] "Ordered Leaves" — 2026-12-11 — One menu, a Cite button, Preferences, and the same chrome for PDF and EPUB

### Changed

- **Settings are in one Preferences window** (menu → *Preferences…*, or Ctrl+,), on four pages: Appearance, Reading, Citations and Files. The main menu now holds only actions. Theme, highlight colour names, textures, resurfacing, OCR languages and the Markdown notes folder moved there from the menu; the citation style and "Never go online" (now *Never look details up online*) moved there from each document's details, since they apply to every document.
- **Document details** shows the citation style it previews in, with a *Change…* button that opens Preferences; the preview follows a change made there.
- **Backup and sync is one window, and setting it up is one click.** "Backup…" and "Sync folder…" are now a single *Backup and sync…* window. It lists the Nextcloud, ownCloud, Dropbox, Syncthing, pCloud, MEGA, OneDrive, Seafile, Insync and Proton Drive folders it finds on the computer by name: choose one and the first backup runs straight away, then once a day. "Another folder or drive…" is there for anything else. The top line says when the last backup was made.
- **Restore uses the newest backup** without hunting for its folder; "Choose Another…" picks an older one.
- **Reading on more than one computer** is in the same window. Choosing a sync folder (or stopping) closes Pereplyot and opens it again by itself, instead of asking you to restart.
- **Conflict copies merge on their own,** at start-up and every hour while the notes are in a sync folder. The "Merge conflicts now" button is gone.
- **A View menu in the PDF reader's header** holds how the pages are shown: Single page, Continuous, Two pages or Reading; Fit width and Fit page; page colours (Normal, Dark, Sepia); Rotate; the three panel layouts (just the page; page and notes; page, notes and notebook); split view; and Fullscreen. The Two-page and Continuous buttons left the header, and Rotate, the page-colours button and the fit button left the status bar.
- **The status bar names its panels:** *Reading*, *Notes* and *Notebook*, each bold while it is on. The notes list's button moved there from the header, and the notebook's pencil icon became its name.
- **EPUBs look and mark like PDFs.** The same header (View, the `A 1 2 3 4` palette, the mark style) and the same named status-bar toggles (*Pages*, *Notes*, *Notebook*, with *Aa* for the text's look). Choose a colour and each selection is marked at once, in the style the drop-down picks; leave it on **A** and a selection offers its menu as before. 1–4 mark a selection made with the keyboard. The *Apply* button and the mode drop-down are gone. The EPUB's View menu holds scrolling or pages, text size (with the current size), page colours, the panel layouts and Fullscreen; text size left the ≡ menu, and the moon button left the status bar for View → Page colours.
- **Fullscreen moved into View** (and F11), so the header has one button fewer.
- **Every button has a name for screen readers**, including the note rows' delete and bookmark buttons, pinned figures and notebook cards; the smoke test now checks this through the accessibility tree, as Orca sees it. The page counter is announced as "Page numbering", the button it is.
- **The History list's second lines are easier to read**: their dimmed text was below the 4.5:1 contrast minimum in light mode.
- **The zoom shows as a percentage** between − and +; clicking it offers Fit width, Fit page and 100%.
- **The reader's own Maximize button is gone;** the window's title-bar controls already do it.
- **The sidebar tab "More" is now "References",** after what it mostly holds; the index and the figure list are still in its menu.
- **"Add to Kartoteka" moved to the new Cite button,** and only shows when Kartoteka is installed, instead of offering a hand-off that could only fail.
- **One menu per window.** The reader's ⋮ More button is gone: its rows (add a note, page numbering, export, save a copy, split view, text size in EPUBs, open in a new window) are now the top section of the ≡ menu, headed *This document*, with *Document details…* and *Add to Library* beside them. The rest of ≡ is the app's, as before; on the start page only that part shows.

### Added

- **A Cite button in the reader's status bar** (Ctrl+Shift+C), in PDFs and EPUBs. It shows the document's title, authors and year, and offers everything citing needs in one place: copy a footnote or reference (at the page you're on), copy the BibTeX or the `@key`, save a `.bib` or `.ris` file for Zotero, JabRef, Mendeley, EndNote or any other reference manager, add the document to Kartoteka, or edit its details. A document without details says so and offers *Add details…*.
- **Clicking a PDF's title** in the header opens its Document details.
- **A Keyboard shortcuts window** (Ctrl+?, or menu → *Keyboard shortcuts*, or Ctrl+K), listing every reader key by what it does, with which reader it applies to. Ctrl+K's key hints come from the same list, so the two always agree.
- **F6 and Shift+F6 move between panels** — contents, page, notes, notebook, status bar, header — and a screen reader names each pane as focus lands in it.
- **In an EPUB, 1–4 with nothing selected choose the colour**, as they do in a PDF.
- **A Library card's right-click menu** has *Copy BibTeX*, and *Add to Kartoteka* when Kartoteka is installed.
- **Look-up sites can be edited in Preferences → Citations** — add one (a name and an address with `{q}` where the words go), remove one, or restore the starting set. They used to live only in `config.json`.
- **Ctrl+,** opens Preferences, and the menu shows the shortcuts for Open and Preferences.
- **A quiet "Not backed up" caption** on the status bar while your notes are on this computer alone, and "Backup failed" if the last automatic backup did not work. Either opens the Backup and sync window; neither shows when all is well.
- **"Add details to cite…"** in the selection menu, when a document has no details yet. "Copy as footnote" and "Copy as reference" used to stay hidden until then, with Ctrl+K as the only way to the details; a citation copied without them now offers an **Add details** button too.

## [0.30.1] "Plain Stitch" — 2026-12-05 — Print keeps text as text, on the suite's shared print window

### Changed

- **The Print window is now the Fond suite's own,** shared with Zerkalo and Sputnik (the `fond-print` crate in fond-core), so printing looks and works the same in each. Nothing is lost from 0.30.0.
- **Save as PDF and direct printing keep text as text** when nothing needs repainting (no background removal, lightening, black and white for a saved file, trimmed margins, page numbers or marks). The PDF is a fraction of the size, sharp at any zoom, and its text can be selected. Anything that does need pixels is drawn as before.
- **The margin you set is the only margin.** Before, the printer's own default margins were added on top, so a page set to 0 mm still came out inset.
- **Two pages to a sheet and booklets on a single sheet of paper** no longer shrink twice.

## [0.30.0] "Folded Quire" — 2026-12-05 — Print straight to the printer, notes, booklets

### Added

- **Print straight to the printer.** The Print window now has the printer, copies, one- or
  two-sided, and black and white in it, and Print sends the job there: no second dialog. The
  system's print dialog is still there, from the arrow beside Print (Ctrl+Shift+P), for settings
  this window doesn't have. Where no printer can be found, Print opens the system's dialog as
  before. The flatpak now asks for access to CUPS, which this needs.
- **Print your notes.** "Your notes" in What to print sets every mark's words, your comments and
  tags out as a handout, under the printed page each is on, top to bottom, with the colour's meaning
  named beside it.
- **Black and white.** Pages print in greys, and a highlight keeps its meaning through the texture
  each reading colour has (the same ones as "Textures on marks"), so a mono printer no longer turns
  four kinds of highlight into one.
- **Two or four pages per sheet, and booklets,** shown in the preview as they will print. A booklet
  puts its pages in folding order and sets two-sided printing on the short edge for you.
- **EPUB chapters use the same Print window.** The chapter is set out as pages on the paper you
  choose, so it gets the preview, paper, pages per sheet, black and white, background removal and
  Save as PDF that PDFs have. If it can't be set out, Print falls back to the reader's own dialog.
- **A narrow Print window** puts the preview above the settings rather than beside them.
- **Save as PDF.** The Print window can save the sheets it previews straight to a PDF file, with
  everything you set there (trimmed margins, background removed, your highlights), without going
  through the system's print dialog. A note confirms it, with a button to open the file.
- **Paper and orientation in the Print window**, so the preview shows the sheet you will actually
  get. "Match each page" (the default) prints landscape pages, such as slides and wide tables, on
  landscape sheets and the rest portrait.
- **Fit text to paper.** A new Scale choice trims a page's white margins and fits what is printed
  on it to the paper, so a journal article set small in wide margins prints larger.
- **Background colours found for you.** When you turn on "Remove background colours", the page's
  own tints are listed with how much of it they cover, each with a Remove button, and the switch
  says when a page is printed on a colour. Picking colours off the preview still works, but no
  longer needs a mouse.
- **An "Original" button** under the preview shows the page untouched, as holding the sheet does,
  for keyboard and screen-reader users too.
- Ctrl+P prints and Ctrl+S saves as PDF from inside the Print window; Page Up and Page Down move
  between sheets. Long jobs show their progress, and a failed job says why, naming the printer.

### Changed

- The Print window's settings are grouped as What to print, Text, Paper, On each sheet and Clean up
  the pages. The preview and the settings each take half the window, and the sheet no longer
  changes size as the notes and buttons under it change.
- A page printed on a colour is no longer called grey by the "Lighten scanned pages" hint.
- "Number each sheet" is now "Number each page", since a sheet can carry several. The note that
  the print dialog numbers a job's pages from 1 now says it is about the system's dialog.
- Every control in the Print window has a name a screen reader can read (sheet arrows, colour
  buttons, sliders), the preview describes the sheet it shows, and a page range that can't be
  printed is marked invalid, not only coloured red.

## [0.29.0] "Clear Gutter" — 2026-12-04 — Two-column selection, selections saved as highlights

### Fixed

- **Selecting in a two-column PDF stays in its column.** Columns were only recognised when nothing at all
  crossed the gap between them, so a running head or abstract set close above them, a page number centred
  between them, or one long word poking into the gap made the whole page read as one column, and three
  lines dragged in the left column took the three beside them in the right. Lines that run across the gap
  are now set apart as full-width bands and the columns either side of them are read one after the other
  (Reading mode reads them in the same order).
- The note window opened from a selection now puts the cursor in the note, not on the quoted words.

### Changed

- **A selection is a highlight as soon as you make it.** Dragging over text saves it as a highlight in the
  current colour, listed in the notes straight away under its page. The menu that opens changes its colour
  (or press 1–4), makes it an underline or strike-out, adds a note to it, or removes it ("Remove highlight");
  Copy, Look up and Print still work on it. One Ctrl+Z takes the mark away, colour change and all.
- **Pages are numbered as printed even when the PDF doesn't say.** For a PDF with no page numbering of its
  own (a journal article that starts on page 347, say), Pereplyot reads the number printed at the head or foot
  of pages through the document and, where they agree, numbers every page by it, so marks, citations and the
  page box say "347" rather than "1". Numbers you set yourself still take precedence.
- **The notes list is grouped by page**, under headings like "Page 347 (1)" that go to that page; a new mark's
  card is brought into view. The filter that narrows the list to the page you are reading is now labelled
  "Only this page".

## [0.28.0] "White Ground" — 2026-12-04 — Print without the coloured backgrounds

### Added

- **Remove background colours when printing.** A book set on a blue page, or with tinted boxes and
  asides, looks fine on screen and empties the toner on paper. In the Print window, switch on "Remove
  background colours" and click a colour on the preview: it prints as white paper. Pick as many as the
  page needs. Black text on the colour stays black with its edges smooth, and other colours (red text,
  pictures) are left alone. "Similar shades" sets how near a shade must be to go too.
- **You can see what you've removed, and take it back.** Each picked colour is listed with its name,
  a swatch and how much of the page it covers, and can be removed from the list. Every pick and removal
  can be undone and redone (Ctrl+Z, Ctrl+Shift+Z, or the arrows), and a note with an Undo button
  appears after each. The preview shows the page as it will print; "Show what's removed" marks the
  removed colour with a grey check, and holding the sheet shows the page untouched.
- The colours are remembered for each document once you print with them, not for every book.

## [0.27.0] "True Folio" — 2026-11-30 — Page numbers read off the page, and a print preview of every sheet

### Changed

- **One way to name a page, everywhere.** A page is named by the number printed on it, with the file's own
  count in brackets where the two differ: "iv (4)". The status bar shows the printed number and "(4 of 320)"
  beside it (the percentage moves to its tooltip there), Back and Forward name printed pages, and the same
  convention is typed back: "12" goes to printed page 12, "(12)" to the twelfth page of the file. A page that
  doesn't exist says which number it couldn't find.
- **Page numbers you set are easier to get right.** Click the page counter in the status bar (or "Set page
  numbering…"). Pereplyot reads the number printed at the head or foot of the page and the pages beside it and
  fills it in, so setting a scan's numbers is usually one click; you can also type it yourself. The dialog shows
  what that does before you commit: the pages count on from it back to page 1, the front matter before page 1
  becomes i, ii, iii instead of keeping file numbers that clash with the printed ones, and it names what the
  last page becomes. Mistakes are flagged as you type, and removing your numbering is a button rather than an
  empty box. It now also works on a PDF that numbers its own pages wrongly: yours replaces the PDF's, and
  removing it brings the PDF's back. Search results across your documents use your numbers too.
- **Printing shows each sheet as it will come out.** The Print window has a preview beside its settings that
  steps through every sheet of the job and follows each setting as you change it — margins, scale, the text's
  face and size, lightening.
- **Your highlights print.** Highlights, underlines, strike-throughs and clipped areas print over the pages,
  as a marker pen would mark them, so the words under a highlight stay dark. A switch leaves them off.
- **Printing by the numbers on the page.** The page range is typed as printed ("12-30, iv"; a file page in
  brackets), and the Print window says what will print as you type — or what is wrong, with Print held back
  until it is fixed. A PDF with a table of contents gets "Section:" choices for the parts the current page is
  in, so a chapter prints without looking up its pages.
- **Scans print clean.** "Lighten scanned pages" is a switch that folds away when off and remembers its
  strength, now full strength to start with, so grey paper prints white. It also clears the scanner's dark
  edges and the shadow down the spine. It says so when the page you are printing would come out grey. Hold
  the preview to compare with the page untouched.

### Fixed

- **A page range chosen in the system print dialog stuck to the next job.** It now starts on all of the job's
  pages each time, so a second print can't quietly leave pages out.
- Notes, bookmarks, the command palette's "Go to page", a layer's "no marks on page" message and a note's title
  all name pages the same way as the status bar.

## [0.26.0] "Steady Leaf" — 2026-11-29 — A page that stays put, and scans that print clean

### Fixed

- **The page no longer jumps while you read.** When Pereplyot finished reading a document's page sizes
  (a few moments after opening, and only for books whose pages differ in size, as scans often do), it rebuilt
  the view and snapped to the top of the current page. It now keeps the spot you were at, to the line. The
  same went for coming back to a tab or switching view modes: you return to where you were within the page,
  not its top.

### Changed

- **Printing says what it will print.** The Print window has a "Will print" line naming the pages the way
  the document numbers them, then the file's own number from 1 in brackets ("iv (4) to 1 (5)"), and says how
  they are numbered inside the print dialog and its preview (always from 1, whatever pages you chose). The
  page range is by file page and says so. A new switch marks each sheet with its page number in the same form.

### Added

- **Print scans without the dark background.** A "Lighten background" slider, with a live preview of the
  page, raises each scanned page's paper tone toward white and leaves the ink and layout where they are. Off
  by default; the setting is remembered.

## [0.25.0] "Held Margin" — 2026-11-17 — Where you were, for Porog

### Added

- **What's new, for Porog.** `pereplyot --whats-new-json` (flatpak command `pereplyot-whats-new`) prints the newest release's name and what changed as one line of JSON; Porog shows it from the icon on this app's row.
- **Where you were, for Porog.** The status file now also keeps your newest highlight in each document as a
  one-line `context`, which Porog shows under the document's row.

## [0.24.0] "Marked Margin" — 2026-11-14 — Search from Porog

### Added

- **Search from Porog.** `pereplyot --search-json WORDS` (flatpak command `pereplyot-search`) prints the documents and annotations that match as one line of JSON for the Porog launcher; each hit reopens the file, at the annotation for a highlight or note.

## [0.23.2] "Kept Place" — 2026-11-11 — Porog can resume your reading

- **Porog can resume your reading.** Pereplyot now keeps a small status file,
  `~/.local/share/fond/status/pereplyot.json`, listing the last three documents read and where each was left
  ("p. 47 of 312", "chapter 3 of 12"). Porog, the Fond suite launcher, reads it to offer *Resume*. A document
  opened from Kartoteka or Sputnik resumes into that app's notes, as it was opened. Nothing else reads the
  file, and deleting it is harmless.

## [0.23.1] "Clear Glass" — 2026-11-06 — Hover previews on GTK 4.14

- **Fixed: hover previews on GTK 4.14.** The reference preview card is now drawn over the page instead of in a
  popover, which GTK 4.14 on X11 never sized or showed without grabbing input.

## [0.23.0] "Woven Margin" — 2026-11-05 — From reading to writing
Plan II (`READING-TO-WRITING-PLAN.md`), phases 10–14 and 16–19. Scripture references (Phase 15) were left
out on purpose.

- **A bibliographic record for every document (Phase 11).** *Document details…* (Ctrl+K) holds a document's
  type, title, authors, year, journal or book, pages, publisher, DOI/ISBN and citation key. It is filled
  from the file first (PDF and EPUB metadata, a DOI, ISBN or arXiv id found on the first pages, a © year), and each
  field says where it came from. *Look up online* fills the rest from CrossRef, arXiv or Open Library, **only
  when you press it**, and sends only the identifier; *Never go online* hides the button. Citation styles come
  from hayagriva's CSL: **SBL** (second edition: full note, then short, then *ibid.* handled), Chicago notes and
  author–date, Turabian, APA, MLA and the rest. The selection menu gains **Copy as footnote** and **Copy as
  reference** at the printed page. Notebook exports now write a `…-refs.yml` beside them so `@key` citations
  compile on their own. The flatpak gains `--share=network` for that one button.
- **The reference list (Phase 12).** A new sidebar tab, **More → References**, parses the bibliography (APA,
  Harvard, Chicago notes and author–date, IEEE, MLA, SBL, and footnote-only books) and shows where each entry is
  cited, with the sentence around it. Entries you already own are marked ●, and **Open your copy** opens it at the
  printed page the citation names ("Kloppenborg 1987, 41"). *Ibid.* and short notes resolve to their source.
- **Marks that survive a new version (Phase 13).** Open a preprint after annotating its published form (or
  another edition, or an OCR'd copy) and Pereplyot offers to find your notes again **by their words**, not their
  coordinates. Each is exact, moved, uncertain or not found; uncertain and not-found marks are flagged in the Notes
  list, never deleted, and a ✓ confirms one. Document fingerprints (trailer id, DOI, ISBN, title and first words)
  are kept in `documents/`.
- **Synthesis matrix, précis, annotated bibliography (Phase 14).** *Matrix & annotated bibliography…* lays
  sources against your questions (tags), with empty cells shown empty; export as a Typst table, Markdown or CSV, or as
  a Typst annotated bibliography (reference, your summary, then marks under their four meanings). Notebooks: ↑↓ to
  move a quote, a word count, and "Quoted in …" on the Notes list.
- **Index, figures, tables (Phase 16).** **More → Index** reads the back-of-book index (terms, sub-entries,
  ranges, `203n4`, *passim*, *see*) and each locator jumps to its printed page; **More → Figures and tables**
  lists them with captions, and a table can be copied as tab-separated text, CSV or a Typst table.
- **Review (Phase 17).** Opt in (*Review…*), tag a mark `#remember`, and it is asked back as a cloze or as your own
  `Q: … A: …`, at the pace of the FSRS-4.5 memory model; Space shows the answer and 1–4 rate it. Cards live in
  their own files and turning review off removes them.
- **Sync folder and layers (Phase 18).** *Sync folder…* moves your data into a folder Syncthing, Nextcloud or
  Dropbox shares and merges the conflict copies they leave (every mark kept, the later edit wins, nothing deleted).
  *Share my notes on this document…* writes your marks as a layer; *Add a layer…* shows someone else's beside yours,
  outlined with their name, to hide, remove, or take into your own notes.
- **Finishing (Phase 19).** *Look up…* on a selection (Wikipedia, Logeion, PhilPapers, Scholar, Bible Gateway;
  edit `lookup_templates` in the config); a sample document on the Welcome window; the reader's CI now includes the
  smoke test, and it prints the app log and keeps screenshots when a check fails.
- Not done: windowed Reading mode (a far jump in a very long book still stalls), Compare versions, the Info
  sidebar tab and per-shelf styles, thumbnails for figures, hover previews of owned copies, Zerkalo/Iskra
  hand-off, the reading log, and the narrow-window layout.

## [0.22.1] "Full Measure" — 2026-11-05 — Zoom to fit width
- **Zoom to fit width fits the width.** In the continuous view it measured the wrong pane, and on a
  rotated page it ignored that the page's width is its height, so the page could shrink to fit the
  window instead of filling its width. It now measures the pane in view and the rotated page.

## [0.22.0] "Pressed Sheet" — 2026-10-29 — Print
- **Print, from the PDF and EPUB readers (Ctrl+P, or *Print…* in the Ctrl+K palette).** A dialog asks
  what to print: the **selected text** (also in the selection popover and the right-click menu as
  *Print selection…*), **this page**, a **page range** ("1-5, 8, 11-") or the **whole document** for
  a PDF; the current chapter for an EPUB. Selected text is re-set rather than copied off the page —
  line breaks the page imposed are removed — in a typeface (serif, sans, monospace), size, line
  spacing and margin you choose, optionally justified, with the document title at the top, page
  numbers, and a "title, p. 42" source line at the bottom. PDF pages print as they are, fitted to
  the paper or at actual size, with your margins. *Preview* shows the result before it goes to the
  printer, and your choices are remembered.

## [0.21.0] "Open Folio" — 2026-10-18 — Marks fill the notebook
- **Marks go into the notebook by themselves.** With a notebook showing beside the document, every
  new highlight, underline, strike-out, clipped area and note on a selection is added to the end of
  it as a cited quote card, in the PDF and EPUB readers alike — no drag, no + button. With no
  notebook showing nothing is added (and none is created). Turn it off with *Add new marks
  automatically* in the notebook's ⋮ menu.

## [0.20.2] "Facing Leaf" — 2026-10-18 — Two-page view works on both pages
- **Two-page view: select, highlight, underline and clip on the right-hand page.** Only the left
  page of a spread took a drag; the facing page was view-only. Dragging, the live selection
  preview, right-click (edit a mark, add a note) and the hover preview of links and citations now
  work on both pages.

## [0.20.1] "Clean Gutter" — 2026-10-17 — Selection that respects columns
- **Selecting text on a multi-column PDF page follows the columns.** Dragging from the bottom of
  one column into the next used to select a block straight across the gutter, mixing the two
  columns' lines. It now takes the rest of the first column and then the top of the next, in
  reading order, and clipping a rectangle that spans columns gives each column its own text and
  highlight. Single-column pages are unchanged.

## [0.20.0] "Fair Copy" — 2026-10-16 — Scans you can select, selection that holds
- **Text selection in an EPUB no longer breaks off.** Dragging across a passage could stop after one
  letter or one line; the whole drag is selected again. Reading mode on a PDF had the same fault
  (a drag selected a single word) and is fixed too.
- **Scanned PDFs are recognised automatically, and their text is selectable in the normal page
  view.** Opening a scan starts recognising it in the background at once, the page in view first and
  then outward from it, so the words on the page being read are ready before anyone reaches for
  them. Selecting, copying, highlighting, underlining and clipping areas work on recognised text,
  and results are kept for next time. Reading mode recognises on its own too. Before this the first
  page of a scan counted as content, so the offer to recognise never appeared and a scan stayed a
  stack of pictures with nothing to select. Two pages are recognised at once without repeating each
  other's work, and language data added under `~/.local/share/pereplyot/tessdata` no longer gets
  rebuilt under a recognition in progress.
- **"Add to Library" and "Add to Kartoteka…" are in the More menu** (⋮) of both readers, not just
  Ctrl+K, and appear only when they apply. Kartoteka now opens an "Add this file" dialog for the
  file (needs a Kartoteka with that dialog) instead of adding it unseen.

## [0.19.0] "Kettle Stitch" — 2026-10-14 — Notes you can't lose
- **Changes made elsewhere are no longer lost.** If another window or app (Kartoteka, Sputnik, a
  sync client) added an annotation to a document's notes while it was open here, the next save
  kept it but the one after that silently dropped it. Saves now merge with what is on disk by
  annotation id, so additions, edits and deletions made elsewhere are all kept, and they show up in
  the open document straight away instead of after reopening it.
- **Earlier versions of notes** (menu → *Earlier versions of notes…*). A copy of a document's notes
  is kept when you start changing them, then at most once an hour, and before every bulk edit in
  the Notes tab — the newest 20 plus one a day for 90 days. Restore any of them; the notes it
  replaces are kept as a version too.
- **Backup** (menu → *Backup…*). Choose a folder (a synced one, or a backup drive) and Pereplyot
  copies your notes, bookmarks, reading places, notebooks, Library and earlier versions there once
  a day as plain files, keeping the last 14. *Restore from a backup…* brings back only what is
  missing here and never removes or overwrites anything.
- Bookmarks, pins and reading places are protected the same way notes are: a damaged file is set
  aside and the previous copy used, instead of being silently reset to empty.
- A notes file damaged while its document is open is set aside before the next save, rather than
  overwritten.

## [0.18.0] "Loose Leaf" — 2026-10-14 — Text extraction for other apps
- **`--extract-text <file>`** prints a PDF's or EPUB's text and exits without opening a
  window (`-` reads the document from stdin), also installed as the
  `pereplyot-extract-text` command. Sputnik uses it to read PDF syllabi.

## [0.17.2] "Mended Spine" — 2026-10-12
- **A password-protected PDF keeps its outline and printed page numbers.** The unlocked copy
  Pereplyot reads used to lose both; they are now carried over from the original.
- **The unlocked copy is removed when you close the tab**, instead of staying in the cache for a
  day. Anything left behind by a crash is still swept after a day.
- **Dialogs follow a tab that moved.** After dragging a tab into its own window, the dialogs it
  opens (note, export, page numbering, command palette) now belong to the window the tab is in,
  not the one it was opened in.
- **Reading mode no longer widens the window.** Its typography button took the bar past the 1000 px
  default width; it now replaces the Rotate button, which does nothing in Reading mode.
- `capture-screenshots.sh` copies to the website only where the site already shows Pereplyot,
  and at the path the site really uses.

## [0.17.1] "Steady Page" — 2026-10-12
- **Reading mode no longer freezes a long book.** On a 600-page book the window froze for up to
  0.8 s while the text loaded and again at the first click or key press. The text view was wrapped
  in a way that made GTK lay out the whole book at every redraw, and the margin column re-measured
  every page label each time; both are fixed. A far jump forward over text not yet laid out is
  smoother but still takes a couple of seconds on a very long book.
- **The page counter and chapter follow your scrolling in Reading mode.** They stayed on page 1
  (and "Chapter 1") however far you scrolled.
- The README screenshots are redrawn for the single tabbed window, and `capture-screenshots.sh`
  works with it again.

## [0.17.0] "Turned Key" — 2026-10-12
- **Password-protected PDFs open.** Pereplyot asks for the password (and again if it was wrong),
  then reads an unlocked copy it keeps in its cache for a day; your file is not changed. Notes
  stay under the original file's identity. The copy carries the pages but not the outline or the
  printed page numbers of the original.
- **Dragging a tab out of the tab bar opens it in its own window.** It used to snap back with an
  Adwaita critical in the log. A tab now always knows which window it is in, so Back/pop-out/
  re-opening a document that was dragged out still reaches the right window; the pinned Library
  tab stays put.

## [0.16.3] "Quiet Hands" — 2026-10-12
- **Markdown notes are written in the background**, newest version of each document only, so an
  edit never waits for the disk (or a synced folder) to save; and when a document's title changes
  the notes file under the old title is removed instead of being left behind.

## [0.16.2] "Closed Door" — 2026-10-12
- **A crafted link could crash Pereplyot.** Pereplyot opens `pereplyot://` links, and a link
  containing a `%` followed by a non-ASCII character made the link reader panic — closing the app
  from a web page or a document. The same slip was in the EPUB link reader, and a notebook line with a
  setting that had no colon could crash the notebook loader. All three are fixed, and the parsers
  (links, EPUB markup, notebooks, search, anchors, annotation files, page layout) are now fuzzed
  with tens of thousands of hostile inputs.

## [0.16.1] "Light Load" — 2026-10-12
- **Big EPUBs unpack in the background.** A book that has to be unpacked first no longer freezes the
  window while it is; it says it is unpacking, and a second click does not start a second reader.
- **Notes sidebars build 300 cards at a time** with a "Show more" row, so a book with thousands of
  marks opens at once (30,000 annotations: about 21 s down to under 1 s in a debug build).

## [0.16.0] "Narrow Margin" — 2026-10-12
- **The EPUB reader fits on a laptop screen.** It refused to be narrower than about 1,320 px;
  text size, export and "open in a new window" now live in a ⋮ menu (as in the PDF reader) and a long
  chapter title shortens instead of widening the window, so it now needs about 1,050 px.
- **Add to Library** is a command in each reader's Ctrl+K palette, so a book no longer has to be
  found in History first.
- **Settings survive a bad value.** A wrong value for one setting (in `config.json` or the
  typography file) now costs only that setting instead of resetting them all, and an unreadable
  settings file is set aside instead of overwritten. Saves use a unique temporary name and sync the
  folder, and a read that fails for a passing reason (a sync client holding the file) is retried
  before a file is called damaged.
- **History lives with the rest of the data** (the XDG data folder), carrying over from the old
  location on first run.
- **Opening a file no longer hashes it on the UI thread.** A very large book opens without freezing
  the window while it is read.
- A zero-page PDF says so instead of showing a blank page; a language file for OCR that is too
  small to be real is refused instead of silently breaking text recognition; and "Add to
  Kartoteka" says it only adds the file if Kartoteka has a library open.

## [0.15.1] "Tight Binding" — 2026-10-12
Found by an adversarial pass (hostile files, random-input testing, fuzzing, code review):
- **Fixed a hard crash in Reading mode.** A scan with degenerate coordinates (NaN or infinite
  boxes) could send the page layout into unbounded recursion and take the whole app down.
- **EPUBs can no longer reach the network or start your browser.** A book's remote images,
  stylesheets and frames used to be fetched (a tracking vector), and an iframe or redirect inside a
  book could launch the default browser by itself. Web traffic is now blocked, and only a link you
  click opens outside. An EPUB that would unpack to more than 4 GB is refused.
- **Closing a book no longer quits the app while you are using the Library.** Opened from a file
  manager, Pereplyot used to exit when the book closed even if you had been browsing the Library tab.
- **Several files at once.** Selecting a few files in the file manager and choosing Open With opens
  all of them (it used to open none), and a relative path given to an already-running Pereplyot is
  resolved from where you typed the command.
- **History keeps 1,000 documents instead of 50**, so annotations, search and links to older
  books you never added to the Library stay reachable, and a damaged history file is set aside
  instead of silently reset.
- **The Markdown notes folder never overwrites a file that is not its own** — your own note with
  the same name, or another document with the same title (it adds a short id to the name instead).
- **Library thumbnails are made in the background**, one at a time, so a large library no longer
  freezes the app; opening a very large PDF no longer reads it all into memory to hash it.
- Plainer errors: a damaged `.pdf`/`.epub` says so (instead of "only PDF and EPUB files are
  supported"), and a password-protected PDF says why it cannot be opened instead of showing an
  internal error name. Dropping more than 8 files at once opens the first 8.
- **Ctrl+W** closes the current tab and **Ctrl+1** goes to the Library; the window title names the
  book on screen.

## [0.15.0] "Common Room" — 2026-10-10
- **One window.** The library is no longer a window of its own that gets lost behind the reader:
  it is the first tab of the reader window, pinned and always visible, holding Library, History,
  Notes, Notebooks and Search. Opening a book adds a tab beside it; click Library to go back, and
  closing the last book lands you there. A book can still be popped out into a window of its own.
  Opening a file from another app (or "Open With") goes straight to the book, as before.
- A book's scroll position is kept when you switch to another tab and back.
- **Fixed a crash** when adding a document to the Library with the + button in History: the
  library was borrowed twice while the new entry was built.

## [0.14.0] "Quiet Page" — 2026-10-10
- **Reading mode on scanned books.** Footnote markers that the scan turned into stray symbols
  (`novel,*?`, `tales.**`) are matched to their notes by count and order, so notes land beside the
  right line instead of reading "unmatched note"; small body lines above the notes are no longer
  taken for notes; running heads in capitals (or carrying a page number) are dropped even when
  they change every few pages.
- **Endnotes.** A book whose notes are gathered at the back (a section headed "Notes", a list per
  chapter) now gets them beside the markers that cite them: the notes pages are read, matched to
  the body by chapter and order, and left out of the reading text.
- **Cover and title pages stay as pictures.** The sparse pages at the front of a book (and an
  unrecognised cover) are shown whole instead of as garbled text, and Select All (Ctrl+A) leaves
  them out. A scanned first page is no longer sent to OCR.
- **The page-colours button works in Reading mode** and now sets one shared reading theme (normal,
  dark, sepia) for PDFs and EPUBs; the whole Reading surface, margins included, takes the colours.
  EPUBs get the same button in their status bar.
- **Single line spacing.** The spacing slider is now a multiple of the font's own line height, so
  1.0 is single spacing (it used to bottom out near 1.3×); the default is 1.1.

## [0.13.0] "Loose Leaf" — 2026-10-10
- **Markdown notes folder** (menu): keep one Markdown file per document in a folder you choose —
  an Obsidian or Logseq vault, say. Each highlight is a quote ending in a stable block id
  (`^annot-…`) with a link that opens the passage in Pereplyot; the file is rewritten whenever the
  notes change. Off until you choose a folder.
- **Add to Kartoteka** (Ctrl+K, in a PDF or EPUB that is not yet in a library): asks the installed
  Kartoteka to add the open file to its library, so the citation key can come from there. Needs a
  Kartoteka that accepts files on its command line (0.22.0 or later).
- **Search opens on the hit.** Clicking a result in the Search tab or the Notes browser opens the
  document with that word highlighted (`--search=`), and recognised (OCR) text is indexed too.
- **OCR languages you add yourself** (menu → *OCR languages…*): English stays bundled; other
  languages are `.traineddata` files you pick, never downloaded.
- **Resize an area** by dragging its corner handles; the quoted text follows. Areas show a
  **thumbnail on the Notes card**.
- **Note bubbles in Reading mode:** a marked passage with a note gets a small ✎ after it (the note
  is its tooltip).
- **Merging marks is one undo step.**
- **Paginated EPUBs turn pages with a click** in the outer tenth of either side.
- **Notebook export includes clipped EPUB pictures** (copied from the book, keeping their format).

## [0.12.0] "Clear Margin" — 2026-10-09
- **Ctrl+K command palette**, in the PDF reader, the EPUB reader and the launcher: type to run any
  command, jump to a heading or contents entry, to a note (it flashes), or to a page — by number
  or, in a PDF or EPUB with printed pages, by its printed label — and in the launcher to any tab,
  recent document or notebook. *Posture: Read / Study / Synthesise* are palette commands that set
  the sidebars and the notebook in one go.
- **Caret browsing on the page (F7).** Arrow keys move a caret over the page's own text,
  Ctrl+arrows by word, Home/End by line, Up/Down by line keeping the column, carrying on across
  pages; Shift extends a selection, and 1–4 mark it — so a PDF can be read and marked from the
  keyboard alone, on the real page.
- **Welcome / What's New window** the first time and after each update (also in the menu), with the
  release's name; **EPUB covers** on Library cards; a **real app icon**; `capture-screenshots.sh`
  for the README and website pictures; `release-preflight.sh`.
- **Fixed:** a book's own page list (EPUB 3 `page-list`) was never read when the text had no page
  markers of its own — the container file was matched wrongly — so printed page numbers only
  appeared for books that mark them in the text. They now work from the navigation list too.
- **Textures on highlights** (menu, off by default): each of the four reading colours gets its own
  hatching or dots — in the PDF page and in EPUBs — so they can be told apart without colour.

## [0.11.0] "Gilt Spine" — 2026-10-09

- **Search everything you've read.** The new *Search* tab (Ctrl+F in the launcher) searches the
  text of every document in History and the Library — each PDF page and EPUB chapter — together
  with every note and highlight, ranked, with the matched words in bold. “Quotes” find a phrase,
  `#tag` finds notes with a tag, and filters narrow by shelf, colour and date. Documents are
  indexed in the background into a cache that is safe to delete (*Rebuild* reads everything
  again); results open at the page.
- **The Notes tab is an annotation browser.** Group by document or tag, tick notes to select
  several, then recolour, add or remove a tag, export (Typst, Markdown or LaTeX, one cited
  section per document) or delete them together. Documents open in a reader are left alone and
  counted, so a bulk change never fights a live copy.
- **Resurface** (menu, off by default): a few highlights from past reading on the Library page, a
  different few each day, for revision.

- **The default text look is Zerkalo's "LaTeX Look".** Reading mode and EPUBs are now set in New
  Computer Modern, justified, with indented paragraphs and Zerkalo's tighter rhythm, together with
  the printed page numbers in the left margin and footnotes beside their lines. The face is bundled
  in the Flatpak; the *Aa* panel's first font choice is *LaTeX*, and the older choices are still
  there (anyone who had picked one keeps it).
- **EPUBs for scholars.** A book's own page list (EPUB 3 `page-list` or NCX `pageList`, or the
  page breaks in its text) gives the **printed page** you are on, shown beside the chapter; every
  mark remembers it, and exports, *Copy with citation* and notebook quotes cite `p. 214` instead of
  a chapter. **Note references open in a popover** beside the text, whether marked as notes or just
  a superscript number linking to an endnote. **Pages** (status bar) sets the book in columns —
  a spread on a wide window — turned with Space, the arrow keys or the wheel and carrying on into
  the next chapter; it is remembered per book. Marks are found again by their words, the text
  around them and where they were, approximately if the book has changed, and the Notes list says
  when one cannot be found; new PDF marks keep the text around them too. The EPUB reader now has
  the Notebook (**N**), *Connect…*, tags and *Add to notebook* on its Notes cards, and **Clip this
  image** (right-click a picture) keeps a figure that is outlined on the page, shown in Notes and
  exported as a Typst/Markdown/LaTeX figure.
- **The Notebook.** Press **N** (or the *Notebook* toggle in the status bar) for a page of your own
  writing beside the document. Drag a card from the Notes list into it — or press **+** on the
  card, or *Add to notebook* in a mark's right-click menu — and it becomes a quote block showing
  its source, page and colour; click the source line and the document opens at that passage
  (in the tab that already has it, or a new one). Quotes can come from any document, and the
  Notes tab of the launcher drags into it too. A notebook is a plain Typst file under
  `~/.local/share/pereplyot/notebooks/` that compiles by itself and carries each quote's text
  inline, so it reads correctly with Pereplyot closed. The *Notebooks* tab lists them by Library
  shelf; each notebook can belong to a shelf, which follows the shelf when it is renamed.
- **Connections.** *Connect…* on one annotation, then on another — in any two documents — links
  them with a note of how they relate ("contradicts p. 12"). The link shows on both cards, in the
  Notes list and in the notebook, and clicking it opens the other passage. Connections live in
  their own file (`connections.json`), so nothing in your annotation files changes.
- **Export the notebook** to Typst, Markdown or LaTeX with every quote cited — `@key[p. 12]`,
  `[@key, p. 12]`, `\autocite[p.~12]{key}` when the document has a citation key, its title and
  page in words when it does not — plus your own text, notes, connections and the clipped figures.
  Typst gets an optional `#bibliography(…)` line; the exported file and the stored notebook are both
  compiled by the real `typst` in a test. *Open in Zerkalo* saves the Typst and opens it there.
- **Bring in marks made in other readers.** Open a PDF carrying highlights, underlines,
  strike-outs or sticky notes from Acrobat, Zotero, Preview or Okular and Pereplyot offers, once,
  to bring them in as ordinary annotations of its own (colours go to the nearest of the four
  reading colours). Marks it already has are not duplicated.
- **Save a copy with annotations…** (*More* menu) writes a PDF with every mark you have made —
  highlights, underlines, strike-outs, sticky notes and clipped areas, with their colours and
  notes — as standard annotations any reader shows. It always writes a new file, never the
  original. Checked against poppler, which Okular uses.
- **Links that open the passage.** Exports carry a ↗ link on each quotation
  (`pereplyot://open?hash=…&annotation=…`); Pereplyot registers the `pereplyot://` scheme, finds the
  document by its hash in its History, and opens at that page. `--annotation=<id>` does the same
  from the command line, and `file://` URIs are accepted as files.
- **Area capture.** Press **A** (or choose *Area* in the mark-style menu) and drag a box round a
  figure, table or equation: it is kept as a dashed, tinted rectangle on the page with the text
  the page has inside it. Right-click it to add a note, a tag or a colour. When you export
  notes, each clipped area becomes a picture at print sharpness in a `…-figures` folder beside
  the file and a figure in the output — `#figure(image(…), caption: […])` in Typst, an image in
  Markdown, a `figure` in LaTeX; the Typst is compiled by the real `typst` in a test.
- **Sticky notes.** A note that isn't tied to text now has an icon on the page where you put it
  (*right-click ▸ Add a note here*), and shows in the Notes list like any other.
- **A bubble on every mark that has a note**, beside the highlight, so you can see at a glance
  which ones you commented on.
- **A richer Notes list.** Each card has a colour stripe, the kind and page, the quote, your note
  and its tags. Click a card to jump to its mark, which flashes; click a mark on the page and its
  card lights up and scrolls into view. *This page* narrows the list to the page you are
  reading (and follows you), and a tag narrows it to that tag.
- **Tags.** Type `#method` in a note and it is a tag; or pick from the tags already in use in
  the mark's right-click menu. Tags are kept in the annotation file in a way older versions
  of Kartoteka and Sputnik carry along untouched.
- **Change a mark after the fact.** Right-click a mark to change its colour or switch it between
  highlight, underline and strikeout, and *Merge with N overlapping marks* folds marks that
  cross into one (their notes and tags joined).
- **Figures and tables in Reading mode.** A chart, a diagram or a ruled table with a "Figure 3." or
  "Table 2." caption beside it now appears in the text as a picture of that part of the page,
  with its caption underneath or above as an ordinary paragraph; the axis labels and table cells
  that used to be scrambled into the prose are gone from it. Only a drawing with a caption next
  to it is taken for a figure, so underlines and boxed words are left alone.
- **Search in Reading mode.** Hits are marked in the text, the current one strongly, and Next and
  Previous scroll to it.
- **A Contents for PDFs that have none.** A PDF with no outline of its own gets one from the
  headings Reading mode finds, so the Outline tab, the highlighted section and the breadcrumb
  work for it too once its text has been read.
- **Scans you have recognised are searchable.** Search in the page view now looks through the
  text recognised from a scanned page (once you have chosen *Recognise text*), and a recognised
  scan opens straight into Reading mode the next time without asking again. Recognition
  itself reads a scanned line as one type size, so a line of mixed tall and short letters no
  longer turns into several paragraphs or a false heading; tested against the real Tesseract.
- **Tesseract in the Flatpak.** The manifest now builds Tesseract and Leptonica with English
  language data, so *Recognise text* works out of the box in the Flatpak. Other languages put in
  `~/.local/share/pereplyot/tessdata` are used alongside it.
- **Split view keeps its own keys.** Arrow keys, Space, Home/End, `+`/`-`, Ctrl+F, `T`, the 1–4
  marking keys and Esc act on the pane you last clicked in, not always the first.
- **Pinned figures come back.** Pins are kept with the document, with where each card sat, and
  return when it is reopened.
- **Set page numbering** is in the menu on a printed page number in Reading mode's margin, and
  the margin numbers follow the numbering you set.
- **Split view.** *More ▸ Split view: side by side* (or *top and bottom*) opens a second pane of
  the same document beside or below the first, for reading chapter 3 with the endnotes or a
  figure open in the other. Each pane has its own page, zoom, search and selection; they share
  one set of annotations, so a highlight made in either shows in both (and Undo covers it).
  The same menu row closes it.
- **Reopening puts you back on the line, and shows you where.** The reader used to remember only
  the page; it now also remembers how far down it you were (kept with your progress, in this
  app's own settings), scrolls back to that spot, and draws a hairline with **Continue here**
  across the top of the view that fades after a few seconds or as soon as you scroll.
- **The Contents follows you.** The section you are in is highlighted in the Contents list
  (which scrolls to keep it in view), and its path through the book, "Part I › Ch. 3 › The
  Two-Source Hypothesis", sits above the page.
- **Pin a figure.** Right-click a page, choose **Pin a region…** and drag a box round a figure or
  table: it stays on screen as a small floating card while you read on through the pages that
  keep referring to it. Drag a card by its title bar to move it, ✕ to unpin; up to four at
  once.
- **Hover previews.** Rest the pointer on a link to somewhere in the document — a footnote
  marker, "Figure 3", a table of contents entry — and a small popover shows what is there, a
  crop of the destination page, so you can check it without leaving your place; click still
  jumps, and Back returns. Most humanities PDFs have no links on their citations, so it also
  **reads the citation under the pointer** — `[12]`, `(Smith 2019; Jones and Lee 2015a)`,
  `Smith and Jones (2019)` or a superscript number — and shows the matching entry from the
  bibliography at the end of the document. The popover goes away when the pointer moves on.
  (Reading the bibliography takes a moment the first time, in the background.)
- **Back and Forward through everywhere you have jumped.** Back used to exist only for links.
  Now every jump is remembered, whether it came from a link, the Contents, a thumbnail, a note
  or bookmark in the sidebar, typing a page number, Home/End, or a search result: **Alt+Left**
  returns to where you were and **Alt+Right** goes forward again, with the status bar saying
  which page each leads to. Stepping through search results counts as one trip, not one entry
  per match.
- **Reading mode: a PDF that reads like an EPUB.** The old Text view is now **Reading** (the
  named toggle in the status bar, or `T`): the document re-set as clean, restylable text.
  Running headers, footers and page numbers are removed from the flow; two-column pages read
  one column after the other; paragraphs and headings are recognised from indents, gaps and
  type size, and a paragraph that runs over a column or page break stays one paragraph. A
  quiet **printed page number** sits in a left margin at the line where each source page
  begins (click it to copy a citation or jump to the original page), and **footnotes sit in
  a right margin, level with the marker that cites them**, ragged-right and set smaller;
  point at a marker and its note lights up, click either to open a long note. A note with
  no marker is kept and flagged as unmatched rather than dropped. Selecting text and
  pressing 1–4 saves a mark with the exact place of those words on the page, so it shows
  there too, and marks made on the page show in the text. The mode is remembered per
  document. The text is laid out on a background thread while you start reading: 600 pages
  in under a second.
- **Scanned PDFs can be read in Reading mode.** For a document with no text layer, Reading mode
  offers **Recognise text**: Tesseract is run on each page in the background (at 300 dpi, one
  page at a time, never on the window thread), the pages go through the same layout as any
  other PDF and appear as they finish, and each page's result is cached under
  `~/.cache/pereplyot/ocr/` so it is only ever done once. This needs the `tesseract` program to
  be installed; the Flatpak does not bundle it yet. (The text is used by Reading mode only; page
  view search and selection do not use it.)
- **One typography panel for both formats.** The **Aa** button (EPUB header, and the status
  bar in Reading mode) sets font, size, line spacing, column width, margins, justification,
  paragraph style (indented or spaced) and the Light / Sepia / Dark reading theme, once, for
  both the EPUB reader and PDF Reading mode, and remembers it (`~/.config/pereplyot/reading.json`).
  The EPUB reader's separate theme and font menus are replaced by it.
- **Fixed: a mark made in the Text view never appeared until you reopened it.** Marks now
  repaint as soon as they change, like they do on the page.
- **Edit a highlight in place.** Pointing at a highlight, underline or strikeout outlines it;
  clicking selects it and shows a handle at each end. Drag a handle to cover more or less
  text (the new extent follows the pointer, and Ctrl+Z puts it back), press Delete to remove
  the selected mark, Escape to let go. Selecting text and drawing new marks over an existing
  one work as before.
- **Zooming far in on a sharp screen no longer balloons memory.** At high zoom on a 2× display one
  page used to be rendered as a single bitmap of 6500 × 8500 pixels. Pages wider than 3000
  device pixels are now drawn in 1024-pixel tiles, only for the part of the page on screen
  (plus half a screen of margin), over a low-resolution picture of the whole page that shows
  stretched until the tiles arrive. Zoomed to 3.7× on a 2× screen, peak memory is 420 MB
  where it was 1.1 GB.
- **Zooming is smooth and stays where you are.** Pinch, Ctrl+wheel and the zoom buttons used to
  wait 150 ms, then throw the whole page layout away and rebuild it, which flashed blank and
  put you back at the top of the page. Pages now resize as the zoom changes, at most once a
  frame, keeping the point in the middle of the window fixed; each page keeps showing its last
  picture, stretched, until the sharp one for the new size arrives a moment after you stop.
- **Long documents scroll with only the pages you can see.** The continuous view used to build a
  widget for every page of the book up front (600 for a long one) and keep them all. It now
  builds widgets only for the pages near the viewport, with blank spacers standing in for the
  rest, so opening is cheaper and a very long document costs no more to scroll than a short
  one. Scroll position, page tracking and jumping to a page work as before.
- **Thumbnails are drawn by the render thread.** The sidebar's thumbnails used to be rasterised
  one per idle tick on the window thread, so opening the Thumbnails tab on a long book made
  scrolling stutter while they filled in. They now queue behind page renders on the render
  thread, nearest the current page first, and never delay the page you are reading.
- **Dark mode that keeps pictures looking right, plus Sepia.** The night button used to invert
  every colour, which turned photographs and coloured figures into negatives and left
  highlights the wrong colour. It now cycles Normal, Dark and Sepia: Dark flips lightness
  but keeps hue (and stops short of pure black and white to ease glare), Sepia warms the
  page like old paper. Highlights keep their own colours in every mode.
- **Scrollbar ticks in continuous view.** A thin strip along the scrollbar edge marks the pages
  that hold your notes and highlights (in their colours) and every search match, with the
  current match standing out, so the shape of a whole book is visible at a glance.
- **Highlights are drawn over the page instead of into it.** Adding, undoing or recolouring a
  highlight, moving to the next search match, and extending a selection used to re-render
  the whole page with the marks baked into its pixels. The marks are now a separate layer of
  rectangles over the page picture, so those changes repaint in a frame and the page itself is
  never re-rendered or evicted from the texture cache. The facing page in Two-page view gets
  its marks too.
- **Pages are drawn on their own thread, at the screen's real resolution.** Page rendering used
  to run on the same thread as the window, so on a scanned book zooming or paging could
  freeze the whole interface for a frame or more, and pages were drawn at logical size, so
  text looked soft on a 2× or 4K screen. Pages are now rasterised by a background thread at
  the display's scale factor (and redrawn if the window moves to a screen with a different
  one), finished pages are kept in a texture cache so scrolling back is instant, and the
  page you are on is always drawn first. Measured on a 600-page scan: no main-thread stall
  while paging or zooming (it was 24 ms per page at 2×).
- **Large PDFs open faster and use far less memory.** Opening used to parse the whole file
  four times and hold two copies of it in memory, and read every page's label and size on the
  window thread. The file is now opened once and read on demand, and page sizes and printed
  page labels are read by a background thread (the scroll view is laid out assuming pages
  match the first one, and rebuilt only if some page really differs). A 125 MB scan now
  shows its first page in 160 ms (was 284) and sits at 340 MB (was 640).
- **Fixed: a PDF without an outline drew every page as a thumbnail behind the hidden
  sidebar.** Scanned books have no outline, so the Thumbnails tab was "open" and rendered all
  600 pages on the window thread for nothing — seconds of work and ~150 MB. Thumbnails are
  now drawn when the sidebar is shown.
- **Search no longer freezes the window.** Searching a PDF scanned every page on the same thread
  as the window — 330 ms of frozen interface on a 600-page book, growing with length. The
  search now runs on its own thread: the first match is shown within a few milliseconds
  (the counter reads "1 of 12+" while the rest are found), a new search cancels the old one,
  and closing the reader stops it.
- **Fixed: a crash waiting to happen with any second thread — PDFium was never thread-safe.**
  The PDF library's own "thread safe" switch only guards start-up and shut-down, not each
  call. Every PDFium call in Pereplyot now goes through one lock (`pdfium_lock.rs`, generated
  from the library's source by `tools/gen_pdfium_lock.py`), so the render thread and the
  window thread can both use it. Without it the first version of the render thread corrupted
  the heap on 11 of 12 launches.
- **Fixed: a false "This PDF has no text layer" warning, and missing lines in the Text view,
  on PDFs with a rotated page or an offset crop box.** The reader asked PDFium for the text
  inside a rectangle anchored at the page's origin, which comes back empty for a rotated
  page and drops the top lines of a cropped one. Text is now read character by character.
- **Fixed: pressing 1–4 with the selection popover open did nothing** — the popover took the
  keystroke before the reader's shortcut saw it, although the hint line says "or press 1–4".
  The keys now choose the colour from inside the popover too, in both readers.
- **Fixed: the page jumped away from the text you had just marked.** Closing the selection
  popover returned keyboard focus to the page, and GTK scrolled the window to reveal it — on
  any page taller than the window, every highlight scrolled the view down. Focus now returns
  without moving the scroll position.
- **A failed save no longer leaves a ghost annotation.** Adding, editing or deleting an
  annotation (and undo/redo) is rolled back if the file can't be written, so what you see
  matches what is on disk.
- Internal: `pdf.rs` and `epub.rs` are now `pdf/` and `epub/` modules, and the two reader-opening functions (once ~2,370 and ~1,500 lines) are ~290 and ~330 lines of builders and wiring; every annotation change in both readers now goes through one store
  (`annotation_store.rs`) that saves it, records undo/redo as small steps instead of copying
  the whole annotation list, and tells the page, the Notes sidebar and the undo buttons to
  update — replacing about twenty hand-written snapshot/save/redraw sequences.
- Internal: `PEREPLYOT_PERF=1` prints timed trace lines (open, page renders, search) to stderr, and `tests/perf/` generates large synthetic PDFs and measures them against written budgets.
- Internal: a headless smoke test (`tests/smoke/run.sh`, run in CI) drives the real app under
  Xvfb through open → select → mark for PDF (plain, cropped, rotated) and EPUB, and checks
  the saved annotation, that the highlight is drawn, and that Ctrl+Z / Ctrl+Shift+Z undo and redo it.
- **Fixed: a highlight dragged along a line no longer loses its trailing full stop, comma or
  quote mark** (it was kept only if the pointer happened to cross the glyph's ink), so quotes
  saved and exported by Typst/LaTeX/Markdown are complete.
- **Fixed: dragging over one line of an upright page that carries `/Rotate 90` selected the
  whole page.** Selection now follows the page as it is displayed (landscape scans stored on
  a portrait sheet are common).
- **Annotation files from a newer version are no longer set aside as damaged.** An
  annotation kind or field this version doesn't know is kept untouched through a load and
  save (fond-core now tolerates both).

## [0.10.0] "Fair Copy" — 2026-10-06

- **Typst, LaTeX and Markdown export, grouped by what your colours mean.** The export dialog
  (Typst is the default) lays quotes out under "Key idea / thesis", "Evidence / support",
  "Connection / implication" and "Problem / question" headings — or in document order — and
  cites them against a bibliography key: `#quote(block: true, attribution: [@key[p. 42]])` in
  Typst, `\autocite[p.~42]{key}` in LaTeX, `[@key, p. 42]` in Markdown. Launched from
  Kartoteka the key is the vault's citation key; otherwise you type it once and it's
  remembered for that document. Printed page labels are used for the page. "Copy with
  citation" in the selection popover does the same for a single quote.
- **Select first, then mark.** The PDF reader now starts in text-selection mode; releasing a
  selection offers the four colours, underline, strike-out, a note, copy, and copy with
  citation. The EPUB reader gets the same popover. Keys `1`–`4` mark the current selection
  (or switch the paint colour when nothing is selected). A note made from a selection now
  stores the quote as the quote instead of pasting it into the note text.
- **Library shelves.** Create named shelves, move documents between them from the card's
  right-click (or Menu key) menu, rename or delete a shelf (its documents are kept), sort by
  recently added or title, and resize the cards with a slider. Cards show reading progress.
- **Notes tab:** search every note and highlight across all documents, or show only one
  colour's meaning (all your "Problem / question" highlights, say); activating a result opens
  the document at that spot.
- **PDF Text view** for screen readers, low vision and keyboard-only reading: the document's
  text reflowed into a real text widget you can resize (Ctrl+plus/minus), select with
  Shift+arrows, and mark with `1`–`4`. Marks made there also appear on the page.
- **PDF links work** — footnotes, cross-references and web links — with a Back button
  (Alt+Left) to return to where you were.
- **Scanned PDFs:** a warning when a PDF has no text layer, and, if `ocrmypdf` is installed,
  a one-click OCR that writes a searchable copy next to the original.
- **Notes follow a changed file.** If a file is re-saved or OCR'd, Pereplyot offers to bring
  its annotations, bookmarks and reading position over to the new version.
- **Safer saving.** Annotations, progress, library and settings are written atomically with a
  backup; a damaged file is set aside and the backup restored instead of being silently
  replaced by an empty one; annotations added by another window or app are merged rather than
  overwritten. Reading position is saved every few seconds, and the EPUB reader saves it
  before quitting.
- **Faster, lighter PDF reading.** The document is parsed once; continuous mode keeps only
  nearby pages in memory; undo, redo and invert-colours no longer redraw the whole book;
  Library thumbnails are cached.
- **Accessibility:** icon-only buttons have names; colour swatches carry their number; page
  keys no longer steal Space and the arrow keys from focused buttons; sidebar entries and EPUB
  search results are reachable by keyboard; Ctrl+plus/minus/0, Ctrl+scroll and pinch zoom;
  Ctrl+F searches a PDF.
- **Fixed:** Ctrl+Shift+Z never redid; messages ("Highlight added") appeared in the hidden
  launcher instead of the reader; EPUB undo stayed disabled after marking; closing the
  selection popover dropped keyboard focus into the page-number box; the reader now has the
  app menu (theme, highlight labels, about) even when launched by Kartoteka or Sputnik.
- EPUB: book scripts no longer run, external links open in your browser, and an interrupted
  first open no longer leaves a half-extracted cache.

## [0.9.0] "True Register" — 2026-10-03

- **Fixed: PDF text selection and highlighting missing the text under the pointer.** On many
  publisher and scanned PDFs the page area doesn't start at the corner of the page's
  coordinate space, and some pages carry their own rotation. The reader assumed neither,
  so a drag could select a different line than the one you dragged over, draw the
  highlight somewhere else, or land on blank margin and select nothing at all. The drag
  preview, the saved highlight, right-click hit-testing, search matches, and highlights
  imported from the PDF itself now all line up with the text on these pages too.
- **Copied and saved text keeps its spaces.** Many PDFs (LaTeX and Typst output among them)
  place words without storing space characters, and selections from them came out as one
  run-together word. Text copied from a selection, and the quote saved with a new
  highlight, now keeps the word breaks.
- **Right-click to copy text (PDF):** "Copy selected text" after a Select-text drag, and
  "Copy highlighted text" (or underlined / struck-out / noted) on any existing mark.
- **Keyboard page navigation works wherever focus is in the reader window**, not only
  inside the page area: after clicking a toolbar button, the tab bar, or anywhere in the
  window. Menus and drop-downs still get their own arrow keys, and typing in the page
  number, search, or a note is unaffected. The numeric keypad's arrow, Page Up/Down, Home
  and End keys work too.

## [0.8.0] "Open Clasp" — 2026-09-29

- **New launch options for Kartoteka and Sputnik:** `--title=<title>` shows the calling app's
  own name for a document (e.g. Kartoteka's bibliographic title) instead of the file's
  metadata title, and `--annotations` opens straight to the Annotations dialog instead of
  the reader (Kartoteka's "Annotations…" now uses this rather than its own built-in copy
  of the dialog). With these, neither app builds in any part of Pereplyot any more — they
  always get whatever version of Pereplyot is installed.
- **Unknown command-line options are now ignored with a warning** instead of refusing to
  open the file, so a newer Kartoteka or Sputnik can't break an older Pereplyot.
- **Fixed: Pereplyot kept running invisibly after its reader was closed**, whenever it had
  been launched by Kartoteka, Sputnik, or a file manager's "Open With". The hidden start
  window was meant to close itself, but GTK ignores a close request on a window that was
  never shown — it's now destroyed instead.

## [0.7.0] "Ochre Thread" — 2026-09-28

- **Highlighting now uses a four-colour reading scheme, always visible in the reader's
  toolbar** instead of a colour drop-down: warm ochre (key idea / thesis — *what is the
  author saying?*), dusty blue (evidence / support — *what supports it?*), sage (connection
  / implication — *why does it matter?*), and terracotta (problem / question — *what needs
  scrutiny?*). Click a colour to highlight in it, or the "A" button beside them to switch
  back to plain text selection (PDF). Hovering a colour shows its meaning and what to use it
  for. The Highlight / Underline / Strikeout choice stays as a small drop-down next to the
  palette.
- **The colour labels are editable** — "Highlight labels…" in the menu. Renamed labels show
  in the toolbar tooltips and next to annotations in the Notes and Annotations lists.
- **Two-page and Continuous are now icon toggles** in the PDF toolbar, freeing header space.
- Highlights made before this keep the colours they were drawn in.
- Fixed a formatting-check failure that had left CI red since 0.6.0.

## [0.6.0] "Wide Margin" — 2026-09-24

- **Notes and highlights, reworked to match how other readers (Kindle, Apple Books, Foliate)
  handle them.** Margin notes were limited to a single line (a plain `Entry`, silently eating
  anything past the first Enter) everywhere a note could be edited — the right-click menu on
  a highlight, both readers' Notes sidebars, and the Annotations dialog. All four now use a
  small multi-line editor that still saves automatically when it loses focus, with no new
  button to press.
- **Every annotation list now shows its highlight color** as a small swatch next to the page/
  chapter and kind (the Notes sidebars, the right-click menu, and the Annotations dialog) —
  previously only the on-page highlight itself showed color; the lists were plain text.
- **The Annotations dialog now shows the quoted passage**, not just the location/kind and
  note — it already rendered this way in the on-page Notes sidebars and in the Markdown
  export, but the dedicated dialog had left it out.
- **The Annotations dialog gained a search field**, filtering the list by the highlighted
  text, the note, and the page/chapter as you type.

## [0.5.0] "Turned Leaf" — 2026-09-23

- **Page thumbnails moved into the Contents sidebar**, as a second tab alongside Outline —
  a linked "Outline" / "Thumbnails" switcher above the sidebar's list, sharing the same
  panel Outline already used instead of a separate popup window. Thumbnails still rasterize
  lazily (one page per idle tick, nearest-to-current-page first) and only once the tab is
  actually shown. A PDF with no outline now opens the sidebar to Thumbnails by default
  instead of disabling the sidebar toggle entirely, since thumbnails are always available
  even when there's nothing to show in Outline.
- **Fixed: reopening a document didn't actually resume at the last-read page.** The page
  counter correctly showed the saved page (e.g. "6 of 10"), but the visible content was
  always page 1 — continuous scroll mode (the default) tried to scroll to the saved page in
  the same call that built the page list, before GTK had laid out the new content, so the
  scroll silently clamped back to the top. Fixed by deferring that scroll to the next idle
  cycle, after layout has actually happened.

## [0.4.1] "Slim Gutter" — 2026-09-23

- **Reader chrome consolidated to reclaim reading space.** Both readers used to show two
  header rows (the shared reader-host window's own header, plus a second `HeaderBar` nested
  inside each tab for its sidebar/undo-redo/mode/etc. controls) and, for the PDF reader,
  three separate bottom rows (its own page-nav/zoom bar, a permanently-visible search bar
  above the page, and the host window's own footer bar below everything). All of that is now
  one header row and one status-bar row per tab: each reader hands its controls to the host
  header instead of packing its own (`fond-read-gtk`'s `reader_host::set_tab_header`, backing
  a swap keyed on which tab is selected), and the PDF reader's search bar and the host's
  footer widget both moved into its bottom status bar alongside page nav/zoom.
- **Fixed: the Contents sidebar toggle's icon could render as a generic "missing icon"
  glyph** in icon themes that don't ship `sidebar-show-symbolic` under that exact name.
  Now resolved through a themed-icon fallback chain (`fond-read-gtk::set_icon_with_fallback`)
  instead of a single hardcoded name.

## [0.4.0] "Shared Binding" — 2026-09-22

- **New CLI modes**, for Kartoteka and Sputnik to launch this binary instead of embedding
  the reader crate in-process (`fond-read-gtk` pinned copies were going stale — see the
  v0.3.0 entry below's own context): `pereplyot --vault=<root> --key=<key> <file>` routes
  annotations/progress/page-numbering straight into that vault's `notes/<key>.md` /
  `annots/<key>.json`, exactly like Kartoteka's own `KartotekaReaderHost` does today, via a
  new `VaultReaderHost` built on the `fond-bib` crate Pereplyot already depends on.
  `pereplyot --annotations-file=<path> [--progress-file=<path>] <file>` does the plain-file
  equivalent for Sputnik's non-vault-linked course materials. A bare `pereplyot <file>` is
  unchanged. Required switching `main.rs` from `HANDLES_OPEN` to `HANDLES_COMMAND_LINE` with
  its own small argv parser.
- **Fixed (`fond-read-gtk`): closing a reader via its window's own close button never saved
  reading progress or unregistered the open reader** — only an explicit tab-close (its own
  close button, or a keyboard shortcut) ever fired `TabView`'s `close-page` signal, which is
  the only thing `on_tab_closed`'s hooks were wired to. A stale doc comment claimed the
  window-close path already cascaded into it; it didn't. Found verifying the vault handoff
  above actually round-trips resume position, not just annotations. Fixes it for every app
  embedding this crate, not just Pereplyot.
- **`--filesystem=home`** replaces Pereplyot's previous narrow
  `~/.local/share/pereplyot:create` sandbox grant — a vault/material store the CLI modes
  above write into can live anywhere under the user's home, the same reason Kartoteka's and
  Sputnik's own manifests already grant this.

## [0.3.0] "Folded Corner" — 2026-09-22

- **Fixed: the Contents/outline sidebar toggle was completely absent, not just disabled,**
  for any PDF with no embedded bookmarks or EPUB with no table of contents — which is most
  of them. There was no way to tell the feature existed at all for such a document. The
  toggle now always shows in the reader's headerbar; it's greyed out with a "This PDF/EPUB
  has no table of contents" tooltip when the document genuinely has none, and clickable as
  before when it does. Shared fix in `fond-read-gtk`, so it applies to Kartoteka's and
  Sputnik's embedded readers too.
- **Fullscreen and maximize buttons**, plus an F11 shortcut for fullscreen, added to the
  launcher window and to the shared reader window's headerbar.
- **The reader window now shows its own version/changelog button**, bottom right of a new
  status bar, matching the launcher window's — previously only the launcher had one, so
  a document opened straight into its own window (no launcher visible) had no way to check
  the version or read the changelog. `fond-read-gtk` gained a `reader_host::set_host_footer`
  hook so only Pereplyot opts into this (Kartoteka and Sputnik already show their own
  version/changelog on their own main window).
- **Bookmarks.** A star toggle beside page/chapter navigation marks the current page (PDF)
  or chapter (EPUB) as a bookmark — a lightweight "come back to this" marker, distinct from
  a highlight or note. Bookmarks show in the Notes sidebar above your annotations, and the
  'B' key toggles the current page/chapter's bookmark from anywhere.
- **PDF: page navigation via Up/Down and Space/Backspace**, matching the existing
  Left/Right/Page Up/Page Down behavior — Space/Backspace follow the common reader
  convention (Preview, Acrobat).
- **PDF: click-to-turn page zones.** Clicking (without dragging) in the leftmost or
  rightmost 20% of the page turns to the previous/next page, in both paged and continuous
  view.
- **PDF: rotate page**, a view-only 90°-at-a-time rotation for sideways-scanned documents —
  single-page mode only (Continuous/Two-page reset it and disable the control, since
  neither one's layout accounts for a rotated page).
- **PDF: invert colours**, a night-reading mode for scanned/white-background pages, which
  don't otherwise respond to the app's own Light/Dark theme since they're rendered pixels,
  not themed UI.
- **PDF: a reading-progress percentage** next to the page count, and **a page-thumbnail
  grid** ("Page thumbnails…" in the headerbar) for jumping around a long document visually.
- **EPUB: a reading theme (Light/Sepia/Dark) and font-family choice (Default/Serif/
  Sans-serif)**, independent of the app's own theme — a WebView's page content doesn't
  inherit `adw::StyleManager`, and reading typography is a preference people often want
  separate from their OS theme (Sepia being the obvious example neither Light nor Dark
  covers).
- **EPUB: a reading-progress percentage** next to the chapter count.
- **Export notes & highlights to Markdown**, for both PDF and EPUB — bookmarks and every
  highlight/underline/strikeout/note, in document order, to a file you choose.

## [0.2.0] "Shared Shelf" — 2026-09-15

- **History is now shared across every app that embeds the reader.** Opening a PDF or EPUB
  from Kartoteka or Sputnik now shows up in Pereplyot's History shelf too, not just
  documents opened through Pereplyot itself — `fond_read_gtk::history` is a new small
  module in the shared reader crate that any host can call, writing to one real path under
  `~/.local/share/pereplyot/` that Kartoteka and Sputnik (which already hold broad home
  access, the same way they already share a Kartoteka library between their own sandboxes)
  can reach directly, and that Pereplyot's own otherwise-minimal sandbox now grants a
  narrow, single-directory exception for. One known gap: clicking a history entry that
  another app recorded can still fail if Pereplyot was never granted access to that
  specific file — it'll show a "couldn't read file" toast rather than opening.
- **Fixed: Pereplyot could fail to fully close** when opened purely to view one file (from
  Kartoteka, Sputnik, a file manager's "Open With," or anything else handing it a file
  argument on a fresh launch). The empty Library/History launcher window was being shown
  right alongside the reader in that case — invisible to the user most of the time, but
  still the one window keeping the app alive, so closing the reader you actually came for
  didn't quit the app. The launcher no longer appears on that first open, and now closes
  itself (which lets the app quit normally) once nothing is left open to read.

## [0.1.1] "True Margin" — 2026-09-15

Fixes found by actually using v0.1.0:

- **The PDF reader showed "Reader" twice** — the shared reader window's own headerbar and
  the PDF reader's own inner headerbar both fell back to the window's title, which is now
  a fixed "Reader" shared across every open tab rather than per-document the way it used to
  be. The inner header now shows the actual document title instead of falling back.
- **Keyboard page/chapter navigation now actually works.** It was wired up in 0.1.0 but
  never fired in practice — a focused button, dropdown, or (for EPUB) the page content
  itself could consume Left/Right/Home/End before the shortcut ever saw them. Fixed by
  intercepting those keys ahead of that, while still leaving Left/Right/Home/End alone
  when the page-number or search field has focus, so typing there still moves the text
  cursor normally.
- **The Notes/annotations sidebar toggle moved to the right** of the header, next to
  Contents/outline on the left — it had been sitting on the left in both readers despite
  the code's own comment claiming otherwise.
- **Hamburger menu and status bar now match the rest of the suite**: a hand-built popover
  (Open, Theme, About) instead of a plain menu, and the usual bottom-right `v{VERSION}`
  button that opens the changelog.

## [0.1.0] "Quiet Spine" — 2026-09-15

First cut of Pereplyot as a standalone app: `fond-read-gtk` (the shared GTK4/libadwaita
PDF/EPUB reader already used by Kartoteka and Sputnik) extracted into its own repository,
wrapped in a small launcher — Open, drag-and-drop, a System/Light/Dark theme toggle, and an
in-app changelog viewer. Annotations and reading progress are stored per document under
`~/.local/share/pereplyot/`, keyed by content hash, so a document's sidecar stays portable
between Pereplyot and the two embedding apps.

Extracted from `github.com/calstfrancis/kartoteka` — see that repo's
`docs/READER-EXTRACTION.md` for the boundary survey the crate itself came from.

**Reader (`fond-read-gtk`, shared with Kartoteka and Sputnik once they bump their pin):**
- PDF: zoom-to-fit-width and zoom-to-fit-page, next to the existing zoom in/out.
- PDF and EPUB: keyboard page/chapter navigation — Left/Right (and, for PDF, Page Up/Page
  Down, Home/End).
- PDF: zoom changes (in/out/fit) are now debounced (~150ms), and no longer eagerly
  re-render the entire document's continuous-scroll view when continuous mode isn't the
  visible one — that rebuild is deferred until the next time it's actually switched to.

**App:** replaced the single "Recent" list with two shelves — **Library** (a cover-grid of
documents you've intentionally added; PDFs get a real page-1 thumbnail, EPUBs a placeholder
icon for now — see the code's own note on why) and **History** (every document ever opened,
auto-populated as before, now with an "Add to Library" action per row).
