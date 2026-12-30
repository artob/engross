# Changes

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
