// A template that stands in for `etc/assets/document.typ`, with its variables
// alone, in the same places: inside a string, inside brackets, and the
// body on its own line.
#let style = "formal"
#let revision = "r1"
#set document(title: [Action by Written Consent of the Board of Directors of Example Holdings Corporation], author: "")
#set text(font: "Liberation Serif")

#title([Action by Written Consent], [of the Board of Directors], [of], [Example Holdings Corporation])
#p(1)[The undersigned, being all of the directors, adopt these resolutions.]
#p(1)[#strong[Whereas,] the Company wishes to issue stock;]
#p(1)[#strong[Resolved,] that the Company issues 8,800 shares to the Purchaser.]
#block(breakable: false)[
#p(1)[#strong[Resolved Further,] that the officers are authorized to act.]

#signature(caption: none, sign: none, signer: "Ada Lovelace", [Name: Ada Lovelace], [Date: #blank(mark: ("date", "Ada Lovelace"))],)
]
--- open
--- fields
