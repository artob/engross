// A template that stands in for `etc/assets/document.typ`, with its variables
// alone, in the same places: inside a string, inside brackets, and the
// body on its own line.
#let style = "formal"
#let revision = "r1"
#set document(title: [Amended and Restated Certificate of Incorporation of the Example Company of Delaware, Inc.], author: "#placeholder[Company Name] #emph[Inc.]")
#set text(font: "Liberation Serif")

#title([Amended and Restated Certificate of Incorporation], [of the Example Company], [of], [Delaware, Inc.])
#note[Drafting note: check the #emph[name] of the company.]
#p(1)[#strong[Whereas,] the Company wishes to issue stock;]
#p(1)[#strong[NOW, THEREFORE,] the parties agree.]
#p(1)[#strong[In Witness Whereof,] the parties sign.]
#clause(1, [1.1])[Sale. The purchaser buys 8,800 shares.]
#clause(1, [1.2.])[Second clause.]
#clause(1, [A.])[Recital letter.]
#clause(2, [\(a)])[First letter]
#clause(2, [\(b)])[Second letter]
#clause(2, [\(h)])[Eighth letter]
#clause(2, [\(i)])[Ninth letter, not roman]
#clause(3, [\(ii)])[Roman two]
#clause(2, [\(1)])[Numbered]
#clause(3, [\(iv)])[Roman four]
#clause(3, [\(i)])[Roman one now]
#ragged[Please sign: \_\_\_\_ here.]
#p(0)[Line one \ Line two]
#p(1)[Short link #box[#link("https://x.com")[site]] and a long one #link("https://example.com")[this is a long link text that runs beyond forty bytes].]
#p(1)[\(Parenthetical) start, and #emph[emph]\(paren) and `code`.]
#attachment([Exhibit A], [Form])
#article([Article 2], [Terms])
== Definitions
=== Sub-heading
#record-table(
  columns: (1fr, auto,),
  aligns: (left, left,),
  header: none,
  [Name], [#placeholder[name]],
  [Title], [CEO],
)
#block(breakable: false)[
#p(1)[The parties sign below.]

#signature(caption: [#strong[Company:]], sign: none, signer: "Ada Lovelace", [Name: Ada Lovelace], [Title: CEO], [Date: #blank(mark: ("date", "Ada Lovelace"))],)
]
#signature(caption: [#strong[Purchaser:]], sign: [#field("signature", width: 100%)], signer: none, [Name: #field("name", width: 1fr)], [Date: #field("date", width: 1fr)],)
#signature(caption: none, sign: [Ada Lovelace], signer: none, [Name: Ada \"Countess\" Lovelace \[x\] \*y\*],)
#form([Name: #blank()], [Address: #blank()], [Initials: #field("initials", width: 1fr)],)
#signature(caption: none, sign: none, signer: "“Q” Person", [Name: "Q" Person], [By: #blank(mark: ("by", "“Q” Person"))],)
#pagebreak(weak: true)
#pagebreak(weak: true)
--- open
Drafting note: check the name of the company.
Company Name
meta placeholder
name
--- fields
signature
name
date
initials
