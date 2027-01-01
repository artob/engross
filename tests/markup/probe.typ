// A template that stands in for `etc/assets/document.typ`, with its variables
// alone, in the same places: inside a string, inside brackets, and the
// body on its own line.
#let style = "plain"
#let revision = "r1"
#set document(title: [Agreement of -1 “Foo” Inc.], author: "Jane #emph[Doe]")
#set text(font: "Liberation Serif")

#title([Agreement], [of], [\-1 “Foo” Inc.])
#p(0)[Text bold and .]
=== Sub #emph[head] -1
- item one
- item two

#quote(block: true)[
quote line
two
]

+ first

  para

+ second

```
code
```

#divider()

#p(0)[Two \ lines and a \ break.]
--- open
--- fields
