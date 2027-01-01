// A template that stands in for `etc/assets/document.typ`, with its variables
// alone, in the same places: inside a string, inside brackets, and the
// body on its own line.
#let style = "formal"
#let revision = "r1"
#set document(title: [Plain Memo of], author: "")
#set text(font: "Liberation Serif")

#title([Plain Memo of #placeholder[Company]])
#signature(caption: none, sign: [#field("signature", width: 100%)], signer: none, [Name: #blank()],)
#note[]
#caption[#strong[Bold caption]]
#p(1)[Text #placeholder[unclosed bracket and \[nested \[deep]\] here.]
#p(1)[Sign #field("signature")#field("date") together, and #field("date")x.]
--- open

title placeholder
Company
unclosed bracket and [nested [deep
--- fields
date
signature
signature
date
date
