// This is free and unencumbered software released into the public domain.

// The picture atop `README.md`: the example draft, the PDF that engross
// makes of it, signed, and the command between them. `rake codegen` renders
// it, from `etc/examples/` and the transcript of the command.

#let ink = rgb("#122166")       // the ink of engross's signatures
#let yellow = rgb("#ffe680")    // the highlight of an open placeholder
#let field = rgb("#dbe4ff")     // a field for an e-signature service
#let border = rgb("#d0d7de")
#let panel = rgb("#f6f8fa")
#let mono = "DejaVu Sans Mono"

#let width = 880pt
#let page-width = 292pt         // the signed page, US Letter
#let page-height = page-width * 11 / 8.5
#let body-height = page-height + 36pt  // the cards' bodies, alike

#set page(width: width, height: auto, margin: 1pt, fill: none)
#set text(font: "Liberation Serif", size: 11pt)

// The draft, in an excerpt: its opening, up to its second clause, and its
// signature blocks. Paragraphs are wrapped again, to fit.
#let draft = read("../../etc/examples/agreement.md")
#let lines = draft.split("\n")
#let find(prefix) = lines.position(line => line.starts-with(prefix))
#let opening = lines.slice(0, find("1.2 "))
#let blocks = lines.slice(find("**"), find("## Exhibit")).filter(l => l != "")

#let wrap(paragraph, columns) = {
  let out = ()
  let line = ""
  for word in paragraph.split(" ") {
    if line == "" {
      line = word
    } else if line.len() + 1 + word.len() <= columns {
      line += " " + word
    } else {
      out.push(line)
      line = word
    }
  }
  if line != "" { out.push(line) }
  out
}

#let rewrap(lines, columns) = {
  let out = ()
  let paragraph = ()
  for line in lines + ("",) {
    if line == "" or line.starts-with("#") or line.ends-with("\\") {
      if paragraph.len() > 0 {
        out += wrap(paragraph.join(" "), columns)
        paragraph = ()
      }
      if line != "" or (out.len() > 0 and out.last() != "") { out.push(line) }
    } else {
      paragraph.push(line)
    }
  }
  out
}

#let excerpt = rewrap(opening, 56) + ("⋮", "") + {
  // A blank line between the two parties' blocks.
  let out = ()
  for line in blocks {
    if line.starts-with("**") and out.len() > 0 { out.push("") }
    out.push(line)
  }
  out
}

// A card, with a header that names its file.
#let card(name, body, inset: 14pt, fill: white) = block(
  width: 100%,
  radius: 8pt,
  stroke: 1pt + border,
  fill: fill,
  clip: true,
  {
    block(
      width: 100%,
      fill: white,
      inset: (x: 12pt, y: 7pt),
      stroke: (bottom: 1pt + border),
      spacing: 0pt,
      {
        for color in (rgb("#ff5f57"), rgb("#febc2e"), rgb("#28c840")) {
          box(circle(radius: 3.5pt, fill: color))
          h(4pt)
        }
        h(6pt)
        text(font: mono, size: 8.5pt, fill: rgb("#57606a"), name)
      },
    )
    block(width: 100%, height: body-height, inset: inset, fill: fill,
          spacing: 0pt, align(top + left, body))
  },
)

#let source = {
  set text(font: mono, size: 11pt, fill: rgb("#24292f"))
  set par(leading: 0.62em)
  show regex("\[[^\]]+\]"): it => box(
    fill: yellow, radius: 2pt, outset: (y: 2pt), it)
  show regex("\{\{[a-z]+\}\}"): it => box(
    fill: field, radius: 2pt, outset: (y: 2pt), it)
  show regex("^#+ .*$"): it => text(fill: ink, weight: "bold", it)
  show regex("\*\*[^*]+\*\*"): it => text(weight: "bold", it)
  for line in excerpt {
    if line == "⋮" { text(fill: rgb("#8c959f"), line) } else { line }
    linebreak()
  }
}

// The signed page, on the gray of a PDF viewer, with a shadow.
#let signed = align(center + horizon, box({
  place(dy: 1.5pt,
        rect(width: page-width, height: page-height, fill: rgb("#00000014")))
  place(rect(width: page-width, height: page-height, fill: rgb("#0000000d"),
             outset: 0.75pt))
  image("../../etc/examples/signed.png", width: page-width)
}))

// The command, and what it reports, from its transcript.
#let session = read("engross-sign.sh-session").trim().split("\n")
#let terminal = block(
  width: 100%,
  radius: 8pt,
  fill: ink,
  inset: (x: 18pt, y: 13pt),
  {
    set text(font: mono, size: 9.6pt)
    set par(leading: 0.7em)
    text(fill: rgb("#8da2fb"), "$ ")
    text(fill: white, session.first().trim("$ ", at: start))
    linebreak()
    text(fill: rgb("#c3cdf5"), session.last())
  },
)

#let arrow = align(center + horizon, circle(
  radius: 17pt,
  fill: ink,
  stroke: 2pt + white,
  align(center + horizon, text(font: mono, size: 18pt, fill: white,
                               weight: "bold", "→")),
))

#grid(
  columns: (1fr, 46pt, page-width + 30pt),
  column-gutter: 0pt,
  align: horizon,
  card("agreement.md", source, fill: panel),
  arrow,
  card("signed.pdf", signed, inset: 18pt, fill: rgb("#e6e9ed")),
)
#v(12pt)
#terminal
