// Pandoc template for Typst that gives a Markdown draft the look of standard
// company paperwork: US Letter, a Times-like face, a centered title in
// capitals, underlined section headings, signature blocks on the right, and
// "Page 1 of 9" in the footer. `filter.lua` calls the functions defined here.

#let style = "$style$"
#let revision = "$revision$"
#let indent = 0.5in
#let rule = 0.5pt + black
#let open-items = counter("open-items")

#set document(
  title: [$title$],
  author: "$author$",
  keywords: if revision == "" { () } else { (revision,) },
  date: none,
)

#set page(
  paper: "us-letter",
  margin: (x: 1in, top: 1in, bottom: 1.15in),
  footer-descent: 40%,
  footer: context {
    set text(size: 8.5pt)
    set par(justify: false)
    let open = open-items.final().first()
    grid(
      columns: (1fr, auto),
      if open > 0 [
        *DRAFT* #sym.dot.c #open open #if open == 1 [item] else [items]
        #if revision != "" [#sym.dot.c #revision]
      ],
      [Page #counter(page).display() of #counter(page).final().first()],
    )
  },
  // The face of a certificate has a border.
  background: context if style == "certificate" and here().page() == 1 {
    place(top + left, dx: 0.6in, dy: 0.6in,
      rect(width: 100% - 1.2in, height: 100% - 1.6in, stroke: 2.5pt + black))
    place(top + left, dx: 0.68in, dy: 0.68in,
      rect(width: 100% - 1.36in, height: 100% - 1.76in, stroke: rule))
  },
)

#set text(font: "$font$", size: 11pt, lang: "en", region: "US",
          hyphenate: false)
#set par(justify: true, leading: 0.65em, spacing: 1.2em)
#show raw: set text(font: "DejaVu Sans Mono", size: 0.82em)
#set list(indent: indent, body-indent: 0.6em)
#set enum(indent: indent, body-indent: 0.6em)
#show quote.where(block: true): it => pad(x: indent, it.body)
#let horizontalrule = align(center, line(length: 30%, stroke: rule))

// Headings: the title is level 1, sections are level 2, clauses level 3.
#show heading: set text(size: 11pt, weight: "bold")
#show heading: set block(above: 1.6em, below: 1.2em)
#show heading.where(level: 2): it => block(underline(offset: 2pt, it.body))

// The title: centered capitals, one line for each argument.
#let title(..lines) = {
  show heading: it => align(center, block(width: 85%, below: 2em, {
    set par(justify: false, leading: 0.9em)
    set text(size: if style == "certificate" { 16pt } else { 11pt })
    upper(lines.pos().join(linebreak()))
  }))
  heading(level: 1, lines.pos().join([ ]))
}

// An exhibit or a schedule: a new page, with the label over the title.
#let attachment(label, title) = {
  pagebreak(weak: true)
  show heading: it => align(center, block(width: 85%, below: 2em, {
    set par(justify: false, leading: 0.9em)
    upper(label)
    if title != [] { parbreak(); upper(title) }
  }))
  heading(level: 1, if title == [] { label } else [#label: #title])
}

// An article: the label over the title, centered.
#let article(label, title) = {
  show heading: it => align(center, block(above: 2em, below: 1.3em, {
    set par(justify: false, leading: 0.9em)
    upper(label)
    if title != [] { linebreak(); upper(title) }
  }))
  heading(level: 2, if title == [] { label } else [#label. #title])
}

// A paragraph, whose first line is indented by the given number of steps.
#let p(level, body) = par(
  first-line-indent: (amount: level * indent, all: true), body)

// A numbered clause: "2.1", "(a)", or the "A." of a recital.
#let clause(level, label, body) = par(
  first-line-indent: (amount: level * indent, all: true),
  [#label#h(0.7em)#body])

// A short line that is centered, on the face of a certificate.
#let centered(body) = align(center, par(justify: false, body))

// A paragraph with blanks drawn in it, which is not justified.
#let ragged(body) = par(justify: false, body)

// A line in bold that stays with whatever follows it.
#let caption(body) = block(sticky: true, body)

// A placeholder that is still open: marked, and counted in the footer.
#let placeholder(body) = {
  open-items.step()
  highlight(fill: rgb("#ffe680"), extent: 1pt, [\[#body\]])
}

// A drafting note: a paragraph that is nothing but a placeholder.
#let note(body) = {
  open-items.step()
  block(width: 100%, inset: 7pt, fill: rgb("#fff3bf"),
        stroke: (left: 2pt + rgb("#e0a800")),
        par(justify: false, text(style: "italic", [\[#body\]])))
}

// Where a party signs offline, for `engross --sign NAME` to find: the label
// of the line ("signature", "date"), the party's name, the page, and the
// place and the width of the room, in points. It doesn't show, and isn't in
// the PDF: `typst query` reports it.
#let sign-here(kind, name) = layout(size => context {
  let at = here().position()
  [#metadata((kind: kind, name: name, page: at.page,
              x: at.x.pt(), y: at.y.pt(), width: size.width.pt(),
              paper: (page.width.pt(), page.height.pt()))) <sign-here>]
})

// A blank to fill in by hand, which runs to the end of its line. One of a
// party who signs offline is marked on the baseline of its line.
#let blank(mark: none) = box(
  width: 1fr, height: 0.8em, baseline: 2pt, stroke: (bottom: rule),
  if mark != none { place(bottom + left, dy: -2pt, sign-here(..mark)) })

// The marker of a field that its signer fills in when signing with a
// signing service: {{signature}}, {{initials}}, {{name}}, or {{date}}, in
// white, so that it doesn't show. The service finds the marker in the PDF's
// text, and stands the field on its baseline, as wide as the marker is. So
// the marker is padded with spaces, inside its braces, to the given width.
// It is set small, to stay clear of the rule beneath it.
#let marker(kind, width) = {
  set text(size: 6pt, fill: white, kerning: false, ligatures: false)
  context {
    let bare = measure("{{" + kind + "}}").width
    let space = measure("{{" + kind + " }}").width - bare
    let spaces = calc.max(0, calc.floor((width - bare) / space))
    box("{{" + kind + " " * spaces + "}}")
  }
}

// The least width of each kind of field, and the height that the service
// draws it at, above its baseline. A date in full needs more than an inch.
#let field-sizes = (
  signature: (2in, 36pt), initials: (0.67in, 24pt),
  name: (2in, 14pt), date: (1.3in, 14pt),
)

// A field to sign with the service, over a rule. By default it is as wide
// as its kind needs, and makes room on its line for its height. With a
// width of 1fr it runs to the end of its line, as a blank does. With one of
// 100% it stands on the rule of a signature block, which gives it its room.
#let field(kind, width: auto) = {
  let (least, height) = field-sizes.at(kind)
  if width == 100% {
    layout(size => marker(kind, size.width))
  } else {
    box(width: if width == auto { least } else { width },
        height: if width == auto and height > 14pt { height } else { 0.8em },
        baseline: 2pt, stroke: (bottom: rule),
        place(bottom + left, dy: -2pt,
              layout(size => marker(kind, size.width))))
  }
}

// A form to fill in: "Label: value" lines, where a placeholder is a blank.
#let form(..lines) = block(breakable: false, width: 100%, {
  set par(justify: false, leading: 1em)
  lines.pos().join(linebreak())
})

// A signature block, on the right half of the page: the capacity in bold,
// room to sign over a rule, then the name, title, and date beneath it. The
// room of a party who signs offline is marked where a field of the
// service's would stand, 3 pt above the rule.
#let signature(caption: none, sign: none, signer: none, ..lines) = block(
  breakable: false, width: 100%, above: 2em, below: 2em,
  pad(left: 45%, {
    set par(justify: false, leading: 0.55em)
    if caption != none { block(below: 0pt, strong(caption)) }
    block(above: 0pt, below: 0.45em, height: 0.62in, width: 100%,
          stroke: (bottom: rule), inset: (bottom: 3pt),
          align(bottom, if sign != none { sign } else if signer != none {
            sign-here("signature", signer)
          }))
    lines.pos().join(linebreak())
  }))

// A table, with a header row that repeats on each page. In a table of two
// columns that has no header, the first column holds the labels.
#let record-table(columns: (), aligns: (), header: none, ..cells) = {
  set par(justify: false, leading: 0.5em)
  set text(size: if columns.len() > 4 { 9pt } else { 10pt })
  let labelled = header == none and columns.len() == 2
  block(above: 1.4em, below: 1.4em, table(
    columns: if labelled { (auto, 1fr) } else { columns },
    align: (x, y) => aligns.at(x, default: left) + top,
    stroke: rule,
    inset: (x: 6pt, y: 5pt),
    ..if header != none {
      (table.header(..header.map(cell => strong(cell))),)
    },
    ..if labelled {
      cells.pos().enumerate().map(((i, cell)) =>
        if calc.even(i) { strong(cell) } else { cell })
    } else { cells.pos() },
  ))
}

$body$
