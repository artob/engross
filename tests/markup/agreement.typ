// A template that stands in for `etc/assets/document.typ`, with its variables
// alone, in the same places: inside a string, inside brackets, and the
// body on its own line.
#let style = "formal"
#let revision = "r1"
#set document(title: [Stock Purchase Agreement of Example Holdings Corporation], author: "")
#set text(font: "Liberation Serif")

#title([Stock Purchase Agreement], [of], [Example Holdings Corporation])
#p(1)[This Stock Purchase Agreement (the "Agreement") is made as of December 31, 2026, by and between Example Holdings Corporation, a Delaware corporation (the "Company"), and Ada \"Countess\" Lovelace \[x\] \*y\* (the "Purchaser").]
#p(1)[#box(image("logo.png"))]
#article([Article 1], [Purchase and Sale])
#clause(1, [1.1])[Sale of Stock. The Purchaser buys 8,800 shares of the Company's Common Stock at a price of \$0.0001 per share.]
#clause(1, [1.2])[Closing. The closing takes place on the date of this Agreement.]
#clause(2, [\(a)])[The Company delivers the certificate.]
#clause(2, [\(b)])[The Purchaser delivers the price, as follows:]
#clause(3, [\(i)])[by check; or]
#clause(3, [\(ii)])[by wire.]
#note[Drafting note: confirm the price with counsel.]
#record-table(
  columns: (1fr, auto, auto,),
  aligns: (left, right, right,),
  header: ([Holder], [Shares], [Price],),
  [Ada \"Countess\" Lovelace \[x\] \*y\*], [8,800], [\$0.88],
  [Founder], [1,000,000], [\$100.00],
)
#block(breakable: false)[
#p(1)[#strong[In Witness Whereof,] the parties have signed this Agreement.]

#signature(caption: [#strong[COMPANY:]], sign: none, signer: "Ada Lovelace", [Name: Ada Lovelace], [Title: Chief Executive Officer], [Date: #blank(mark: ("date", "Ada Lovelace"))],)
]
#signature(caption: [#strong[PURCHASER:]], sign: [#field("signature", width: 100%)], signer: none, [Name: #field("name", width: 1fr)], [Date: #field("date", width: 1fr)],)
#attachment([Exhibit A], [Joint Escrow Instructions])
#p(1)[The Company and the Purchaser instruct the escrow agent as follows.]
#pagebreak(weak: true)
#p(1)[Second page of the exhibit.]
--- open
Drafting note: confirm the price with counsel.
--- fields
signature
name
date
