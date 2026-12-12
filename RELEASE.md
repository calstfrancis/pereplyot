# Pereplyot v0.31.1 "Mended Joint"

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

Fixes from a review of the whole app.

**Scans no longer slow things down.** Reading a scanned book's text in the background used every core when Tesseract came from your system; it now uses one, at low priority. Books opened from Kartoteka or Sputnik read the file once instead of twice, and the Notes tab searches without pausing the window.

**Notes kept safe.** A notes file recovered from its backup copy is now kept, a file that can't be read for a moment is left where it is, joining a sync folder keeps the other computer's newer files, and restore brings back everything that was backed up.

**Fixes.** Whole-book EPUB search no longer crashes on letters such as İ or ẞ, and "Start fresh" on a changed file opens the reader instead of asking again.

### Full changelog

See [CHANGELOG.md](CHANGELOG.md).
