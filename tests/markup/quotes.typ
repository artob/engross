// A template that stands in for `etc/assets/document.typ`, with its variables
// alone, in the same places: inside a string, inside brackets, and the
// body on its own line.
#let style = "plain"
#let revision = "r1"
#set document(title: [Quotes and “dashes” -- with ‘single' quotes], author: "")
#set text(font: "Liberation Serif")

#title([Quotes and "dashes" -- with 'single' quotes])
#p(0)[The Company's Ada \"Countess\" Lovelace \[x\] \*y\*'s shares, the Purchasers' shares, and the "Agreement" (the "Act") or 'quoted' -- en, --- em, ---- four, ----- five,]
- one; … ellipsis…. and "nested 'inner' quote" here.

#p(0)["#emph[Emphasized]" and #emph["inside"] and #box[#link("https://example.com/x")[a "link"]] 'tis '90s rock'n'roll "unclosed and ' lone and "x" y" z.]
#p(0)[Escaped \"quote\" and \'single\' and 5' 10“ tall, ''double'' and """three""".]
#p(0)[A "quote across lines" and the #placeholder[Company]'s "Board" ('Directors').]
#p(0)[Tabs inside and non breaking spaces and trailing. \ Hard break and \ backslash break.]
#p(0)[\~one\~ and #strike[two] and H\~2\~O.]
#p(0)[See #box[#link("https://example.com/a--b")], #box[#link("http://www.example.org")[www.example.org]]. and #box[#link("https://z.io")] or #box[#link("mailto:a@b.com")[a\@b.com]].]
#p(0)[Footnote#footnote[The #emph[note] "here".] and#footnote[Second.] and #placeholder[^missing].]
#record-table(
  columns: (1fr, auto, auto,),
  aligns: (left, center, right,),
  header: ([Left], [Center], [Right],),
  [a "b"], [c], [d],
  [e], [], [],
)
- ☐ todo "item"
- ☒ done

#block[
#set enum(numbering: "1)", start: 1)
+ paren
+ list
]

#block[
#set enum(numbering: "1.", start: 3)
+ starts
+ at three
]

#block[
#block[
Warning

]
An alert.

]
#attachment([Exhibit A], [Form of “Agreement”])
=== Heading with `code` and #box[#link("u")[link]]
=== Heading with `code` and #box[#link("u")[link]]
==== Section
#pagebreak(weak: true)
#p(0)[Image #box(image("img.png", alt: "alt text")) and #box(image("logo.png")).]

#divider()

#p(0)[Text with & entity © and © and \* star \_ under.]
--- open
Company
^missing
--- fields
