# Pereplyot v0.30.0 "Folded Quire"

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

A Print window that prints.

**Print straight to the printer.** The Print window now has the printer in it, with copies, one- or two-sided, and black and white, and Print sends the job there. There is no second dialog to get through. The system's print dialog is one click away, from the arrow beside Print (or Ctrl+Shift+P), for anything this window doesn't offer. If no printer can be found, Print opens the system's dialog as it did before. The flatpak now asks for access to CUPS, the system's print service, which printing directly needs.

**Print your notes.** Choose "Your notes" under What to print and every mark's words, your comments and tags are set out as a handout, grouped under the printed page each is on, top to bottom. Each one names its colour's meaning, so the handout makes sense in black and white too.

**Black and white that keeps your highlights apart.** Pages print in greys, and each reading colour keeps the texture it has under "Textures on marks". A mono printer no longer turns four kinds of highlight into one grey.

**Two or four pages to a sheet, and booklets.** The preview shows the sheets as they will come out. A booklet puts the pages in folding order and turns on two-sided printing on the short edge: print, fold the stack in half, and it reads in order.

**EPUB chapters use the same window.** A chapter is set out as pages on the paper you choose, so it gets the preview, pages per sheet, black and white, background removal and Save as PDF.

**Also in the Print window:** Save as PDF, paper size and orientation (landscape pages print on landscape sheets), "Fit text to paper" to trim white margins, background colours found on the page for you, an Original button to compare with the untouched page, and a layout that works in a narrow window. Every control has a name a screen reader can read.

### Full changelog

See [CHANGELOG.md](CHANGELOG.md).
