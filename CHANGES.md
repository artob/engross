# Changes

## 0.0.4 (2026-12-31)

Comes from crates.io too, for those who build it from its source: `cargo
install --locked engross` installs it, and adding `--features libqpdf`
builds qpdf into it, so that signing and attaching need no qpdf installed.

## 0.0.3 (2026-12-31)

The first version that comes as a download, for macOS and Linux, on ARM
and Intel processors, and for Windows, which needs nothing installed to
make, sign, or attach PDFs. 0.0.2 was to come as one too, but one of its
builds couldn't run.

## 0.0.2 (2026-12-31)

Engross no longer needs other programs installed to make a PDF.

- Makes the same PDFs as before without Pandoc or Typst installed, doing
  their work itself. A few unusual ways of writing Markdown come out
  differently, which `DESIGN.md` lists.
- Can be built with qpdf in it (the `libqpdf` feature), to sign and
  attach without qpdf installed; otherwise, it still runs qpdf for these.
- Fills in a number as the file of values writes it, `1.50` rather than
  `1.5`, and leaves a blank open where the file gives it no value.
- Warns, when checking a draft (`--check`), of each value that it fills
  in otherwise than as it's written, such as `yes` as `true`.
- Takes an author's or a font's name with quotes or backslashes in it
  (`--author`, `--font`).

## 0.0.1 (2026-12-30)

The first version. Engross turns a document written in Markdown, such as
an agreement or a board consent, into a PDF that is ready to sign.

- Lays the document out as standard company paperwork: US Letter, a
  Times-like typeface, a centered title, numbered clauses, signature
  blocks, and "Page 1 of 4" at the foot of each page.
- Marks each page as a draft while the document still has blanks to fill
  in, written in [square brackets], and lists them (`--check`).
- Fills in those blanks from a file of values (`--fill`), or one at a time
  (`--set`), so that one document can be made for many people.
- Leaves fields for a signing service to fill in, where the document marks
  them (`{{signature}}`, `{{date}}`, and the like).
- Signs the document for one of its parties, with their name in
  handwriting and the date (`--sign`, `--date`).
- Attaches other PDFs after the document's own pages, such as a signed
  agreement as an exhibit.
- Makes the same PDF, byte for byte, from the same document, each time.
- Needs Pandoc, Typst, and qpdf to be installed.
