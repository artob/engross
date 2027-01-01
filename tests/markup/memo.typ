// A template that stands in for `etc/assets/document.typ`, with its variables
// alone, in the same places: inside a string, inside brackets, and the
// body on its own line.
#let style = "plain"
#let revision = "r1"
#set document(title: [Memo], author: "")
#set text(font: "Liberation Serif")

#title([Memo])
#p(0)[A plain note, with #emph[emphasis], #strong[bold], and a #box[#link("https://example.com")[link]].]
- One
- Two
--- open
--- fields
