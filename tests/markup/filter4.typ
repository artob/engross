// A template that stands in for `etc/assets/document.typ`, with its variables
// alone, in the same places: inside a string, inside brackets, and the
// body on its own line.
#let style = "certificate"
#let revision = "r1"
#set document(title: [Example Holdings Corp. Stock Certificate], author: "")
#set text(font: "Liberation Serif")

#title([Example Holdings Corp. Stock Certificate])
#centered[Certificate No. CS-1]
#p(0)[8,800 Shares of Common Stock, a very long line of text that runs beyond sixty-four bytes]
#p(0)[Line \ break]
#pagebreak(weak: true)
== Legends
#p(0)[Text after the legend.]
--- open
--- fields
