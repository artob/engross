// A template that stands in for `etc/assets/document.typ`, with its variables
// alone, in the same places: inside a string, inside brackets, and the
// body on its own line.
#let style = "plain"
#let revision = "r1"
#set document(title: [], author: "")
#set text(font: "Liberation Serif")

#p(0)[Text: | a | b | |---|---| | 1 | 2 |]
#record-table(
  columns: (1fr, auto,),
  aligns: (left, left,),
  header: ([a], [b],),
  [1], [2],
)
#p(0)[plain line]
#p(0)[after]
--- open
--- fields
