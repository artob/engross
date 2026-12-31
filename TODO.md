# Task Backlog & Scratchpad

## After 0.0.1

The order is a proposal. Each step keeps the output the same as before it
where it can, and the parity check says where it can't.

- Fill in an unquoted whole number from `--fill` as it's written, not as
  a decimal (`8800`, not `8800.0`).
- Parse the Markdown and write the Typst markup in Rust, in place of Pandoc
  and the Lua filter. Escaping Typst's markup is the main risk here.
- Sign and join PDFs in Rust, in place of `qpdf`.
