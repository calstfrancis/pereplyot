# Pereplyot v0.29.0 "Clear Gutter"

Install via Flatpak:

```bash
flatpak remote-add --user calstfrancis \
  https://calstfrancis.github.io/flatpak/calstfrancis.flatpakrepo
flatpak install calstfrancis io.github.calstfrancis.Pereplyot
```

Already installed? Update with:

```bash
flatpak update io.github.calstfrancis.Pereplyot
```

---

### What's new

Two-column selection, and selections saved as highlights.

**Selecting in two columns stays in its column.** Pereplyot only saw two columns when nothing at all crossed the gap between them. A running head or abstract set close above them, a page number centred between them, or one long word poking into the gap made the page read as a single column. Lines dragged in the left column then took the lines beside them in the right. Lines that run across the gap are now set apart, and the columns either side are read one after the other. Reading mode reads them in the same order.

**A selection is a highlight as soon as you make it.** Dragging over text saves it in the current colour, and it appears in the notes at once. The menu that opens changes that mark: its colour (or press 1–4), underline or strike-out, a note, or "Remove highlight". Copy, Look up and Print still work, and one Ctrl+Z takes the mark away.

**Pages numbered as printed.** For a PDF with no page numbering of its own, such as a journal article that starts on page 347, Pereplyot reads the numbers printed at the head or foot of its pages. Where they agree, every page is numbered by them, so marks, citations and the page box say "347" rather than "1". Numbers you set yourself still take precedence.

**Notes grouped by page.** The notes list is grouped under page headings that take you to the page, and a new mark's card is brought into view. The filter that narrows it to the page you are reading is now labelled "Only this page".

---

### Full changelog

See [CHANGELOG.md](CHANGELOG.md).
