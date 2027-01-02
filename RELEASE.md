# Pereplyot v0.32.0 "Safe Pages"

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

**Links show where they go.** Before a link in a PDF or EPUB opens your browser or mail app, Pereplyot shows its full address and asks.

**Books stay in their own folder.** An EPUB can only load its own files, is unpacked without any links to other files, and can't fill your disk by understating its size.

**Sturdier with odd files.** Covers are checked before they are decoded, pages of absurd shape can't use up memory, and the bundled PDFium moves from 152 to 162.

### Full changelog

See [CHANGELOG.md](CHANGELOG.md).
