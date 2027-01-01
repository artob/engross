// A template that stands in for `etc/assets/document.typ`, with its variables
// alone, in the same places: inside a string, inside brackets, and the
// body on its own line.
#let style = "certificate"
#let revision = "r1"
#set document(title: [Example Holdings Corporation Stock Certificate], author: "")
#set text(font: "Liberation Serif")

#title([Example Holdings Corporation Stock Certificate])
#centered[Certificate No. CS-1]
#centered[8,800 Shares of Common Stock]
#centered[This certifies that Ada Lovelace owns 8,800 fully paid shares.]
#pagebreak(weak: true)
== Legends
#p(0)[The shares have not been registered under the Securities Act.]
--- open
--- fields
