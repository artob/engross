// A template that stands in for `etc/assets/document.typ`, with its variables
// alone, in the same places: inside a string, inside brackets, and the
// body on its own line.
#let style = "formal"
#let revision = "r1"
#set document(title: [Founder Stock Purchase Agreement], author: "")
#set text(font: "Liberation Serif")

#title([Founder Stock Purchase Agreement])
#block(breakable: false)[
#p(1)[This Agreement is made as of December 31, 2026 by Ada \"Countess\" Lovelace \[x\] \*y\*, who buys 8,800 shares.]

#signature(caption: none, sign: none, signer: "Ada Lovelace", [Name: Ada Lovelace], [Date: #blank(mark: ("date", "Ada Lovelace"))],)
]
#signature(caption: none, sign: none, signer: "Charles Babbage", [Name: Charles Babbage], [Date: #blank(mark: ("date", "Charles Babbage"))],)
--- open
--- fields
