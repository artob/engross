// The signature of a party who signs offline, to lay over the pages of a
// PDF: `engross --sign NAME` compiles it, and qpdf lays it over. Each page
// is as large as the PDF's and has nothing else on it.
//
// It draws the name in handwriting (La Belle Aurore, in `fonts/`), in the
// ink of a pen, standing on its mark, at most 29 pt tall; above it, a
// caption, 5 pt and gray, whose baseline is 31 pt above the mark; and the
// date in full, at 10 pt, in the same ink.
//
// The inputs: `marks`, the places to sign, as JSON (see `sign-here()` in
// `document.typ`); `pages`, how many pages the PDF has; `name`, to sign
// with; `caption`; `date`, in full; and `sans`, the font of the caption
// and the date.

#let marks = json(bytes(sys.inputs.marks))
#let ink = rgb(7%, 13%, 40%)
#let gray = luma(40%)
#let (width, height) = marks.first().paper

#set page(width: width * 1pt, height: height * 1pt, margin: 0pt, fill: none)
#set text(font: sys.inputs.sans, top-edge: "baseline", bottom-edge: "baseline",
          kerning: false, ligatures: false, hyphenate: false)
#set par(justify: false)

// The name in handwriting, as large as fits in the width and in the height
// above its baseline, which its ascent may fill. (What is measured has to
// name its own font: `measure()` doesn't see a set rule beside it.)
#let script(name, width, height) = context {
  let hand = text.with(font: "La Belle Aurore", fill: ink)
  let ascent = measure(hand(size: 100pt, top-edge: "ascender", name)).height
  let advance = measure(hand(size: 100pt, name)).width
  hand(size: calc.min(height / ascent, width / advance) * 100pt, name)
}

// Text in the sans-serif font, as large as fits in the width, up to a size.
#let plain(body, width, size) = context {
  let advance = measure(text(size: 100pt, body)).width
  text(size: calc.min(size, width / advance * 100pt), fill: ink, body)
}

#let at(mark, dy: 0pt, body) = place(
  top + left, dx: mark.x * 1pt, dy: mark.y * 1pt + dy, box(body))

#for number in range(1, int(sys.inputs.pages) + 1) {
  for mark in marks.filter(mark => mark.page == number) {
    let room = mark.width * 1pt
    if mark.kind == "signature" {
      at(mark, dy: -31pt, text(size: 5pt, fill: gray, sys.inputs.caption))
      at(mark, script(sys.inputs.name, room, 29pt))
    } else if mark.kind == "date" {
      at(mark, plain(sys.inputs.date, room, 10pt))
    }
  }
  if number < int(sys.inputs.pages) { pagebreak() }
}
