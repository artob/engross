// A template that stands in for `etc/assets/document.typ`, with its variables
// alone, in the same places: inside a string, inside brackets, and the
// body on its own line.
#let style = "plain"
#let revision = "r1"
#set document(title: [Setext], author: "")
#set text(font: "Liberation Serif")

#p(0)["a "b" c" and 'a' 'b' and "'a'" and ''a'' and "a' b" and 'a “b' c“.]
#p(0)[It's 'x' and "-1" and "`code`" and #strong["x"] and "#strong[x]" and “#emph[a]"b".]
#p(0)["Hello," she said. "It's the Company's." 'Twas. "Quote's end"]
#p(0)[\(the "Act") #placeholder["Bracket"] {"brace"} "x"\.y "a"--"b" "1" 2“3 x“y“z]
#p(0)[O'Neil's 'quote' "nested 'deep "deeper" end' end" 'it's']
#p(0)[A "link #box[#link("http://x.com")[inside]] quote" and #box[#link("y")[x]]'s and #box[#link("'s'")[x]] 'a #placeholder[b] c']
#title([Setext])
== Sub
- outer

  - inner "x"
  - inner 2

- loose

- list

```rust
fn main() {}
```

```
indented code
```
--- open
“Bracket”
b
--- fields
