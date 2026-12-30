# Task Backlog & Scratchpad

## 0.1.0: Reproduce the existing pipeline

Each step below is one change. A step that depends on an open question in
`DESIGN.md` waits for its answer. The parity check compares the PDFs of
each step with those of the existing pipeline, outside this repository.

- Make `cli` a default feature, so that `cargo build` and `cargo install`
  build the binary.
- Add the library target, and move everything but the command-line
  handling into it, so that `src/main.rs` is a thin wrapper. The steps
  after this one put their code in the library.
- Bring in the Lua filter, the Typst templates, and the fonts, with the
  fonts' licenses. Build them into the binary, and write them to a
  temporary directory for the programs to read.
- Typeset a draft: spawn `pandoc` with the filter and the template, then
  `typst compile` on its output. This writes the first PDF, in place of
  the `Unimplemented` error.
- Choose the font: the one given, or else the template's own where the
  system has it, or else the bundled one, with a warning.
- Give the template the author, if one is given (open question 1), and
  the Git revision of the draft.
- Report what is still open in a draft and how many fields it has to sign,
  and list its open placeholders (open question 1).
- Fill in placeholders from a YAML file (open question 1).
- Sign for a named party: find where they sign, draw their signature on a
  page of its own with `typst`, and lay it over the PDF with `qpdf`.
  Nothing is signed while a placeholder is open.
- Attach the PDFs that the front matter names, after the document's own
  pages, with `qpdf`.
- Check every option against the existing pipeline, then release 0.1.0.

## After 0.1.0

The order is a proposal. Each step keeps the output the same as before it
where it can, and the parity check says where it can't.

- Use Typst as a library, at a fixed version, in place of the `typst`
  program.
- Parse the Markdown and write the Typst markup in Rust, in place of Pandoc
  and the Lua filter. Escaping Typst's markup is the main risk here.
- Sign and join PDFs in Rust, in place of `qpdf`.
