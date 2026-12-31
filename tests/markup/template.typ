// A template that stands in for `assets/document.typ`, with its variables
// alone, in the same places: inside a string, inside brackets, and the
// body on its own line.
#let style = "$style$"
#let revision = "$revision$"
#set document(title: [$title$], author: "$author$")
#set text(font: "$font$")

$body$
