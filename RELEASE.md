# Pereplyot v0.30.1 "Plain Stitch"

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

The Print window, shared across Fond.

**One print window for the suite.** Pereplyot's Print window now comes from a crate shared with Zerkalo and Sputnik, so printing looks and works the same in all three. Nothing from 0.30.0 is lost.

**Text stays text.** When nothing needs repainting, Save as PDF and direct printing keep a page's text as text: the file is much smaller, sharp at any zoom, and its text can be selected. Background removal, lightening, trimmed margins, page numbers, marks, and black and white for a saved file still draw the page as before.

**Your margins, exactly.** The margin you set is now the only margin. The printer's own default margins used to be added on top.

### Full changelog

See [CHANGELOG.md](CHANGELOG.md).
