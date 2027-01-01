// A template that stands in for `etc/assets/document.typ`, with its variables
// alone, in the same places: inside a string, inside brackets, and the
// body on its own line.
#let style = "plain"
#let revision = "r1"
#set document(title: [], author: "")
#set text(font: "Liberation Serif")

#p(0)[The "Company" and the 'Purchaser' agree. It's the Purchaser's '90s stock.]
#p(0)["Ada \"Countess\" Lovelace \[x\] \*y\*" signs #placeholder[company name]'s copy -- now --- or later… "Quoted 'nested' text."]
#p(0)[He said "yes," and 'no'. Rock 'n' roll. 5' 10“ tall. "Don't," she said.]
#p(0)[See section 2(a)'s terms; the "Shares" (as defined) are "#strong[bold]" and `code "x"`.]
#record-table(
  columns: (1fr, auto,),
  aligns: (left, right,),
  header: ([Name], [Shares],),
  [Ada "the first"], [8,800],
)
#p(0)[A footnote.#footnote[The note, with "quotes".] Text with a \ hard break, and #strike[struck] text, and #box[#link("https://example.com")].]
+ First
+ Second

- ☐ Task
--- open
company name
--- fields
