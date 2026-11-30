# Pereplyot v0.27.0 "True Folio"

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

Page numbers read off the page, and a print preview of every sheet.

**One way to name a page.** Everywhere in Pereplyot (the status bar, Back and Forward, notes, the print window), a page is named by the number printed on it, with the file's own number in brackets where the two differ: "iv (4)". You type pages the same way: "12" is printed page 12, "(12)" the twelfth page of the file.

**Page numbers set in one click.** Click the page counter and Pereplyot reads the number printed at the head or foot of the page and the pages beside it, then shows what that numbering does to the whole book (front matter as i, ii, iii, and the last page's number) before you set it. It also corrects a PDF that numbers its own pages wrongly.

**Printing you can see.** The Print window previews every sheet as you change its settings, takes page ranges as printed ("12-30, iv"), offers the chapter you are in, and prints your highlights the way a marker pen would. Scans come out clean: grey paper turns white and the scanner's dark edges and spine shadow are cleared. Hold the preview to compare with the page untouched.

---

### Full changelog

See [CHANGELOG.md](CHANGELOG.md).
