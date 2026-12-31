# Project Decisions & Considerations

## Objectives

- Engross spins out an existing Markdown-to-PDF pipeline, built on Pandoc
  (with a Lua filter), Typst, and qpdf, into an open-source tool of its
  own.
- Engross makes a single PDF from a single Markdown file. A batch, such as
  one PDF for each row of a table, is for a script around it to make.
- Milestone 0.1.0 reproduces the existing pipeline for a single document:
  for the same input, engross writes the same PDF as the existing pipeline
  does, byte for byte (see "Reproducibility"). To that end, 0.1.0 spawns
  the same programs, with the same arguments and inputs.
- After 0.1.0, engross iterates from there toward a fully self-contained
  Rust implementation, incorporating Typst as a library, and so on, with
  no external programs to install. `TODO.md` has the planned steps.

## The existing pipeline

- The existing pipeline isn't open source. This repository refers to it
  only as "the existing pipeline", names nothing of it but the programs
  that it runs, and keeps no copy of it as a reference.
- The parity check, which compares the PDFs of engross with those of the
  existing pipeline, lives with the existing pipeline, outside this
  repository.
- Engross and the existing pipeline both have qpdf write each PDF with
  `--deterministic-id`, so that every PDF matches byte for byte, signed
  and with attachments too (see "Reproducibility").

## Command-line interface

- The synopsis is `engross contract.md [-o contract.pdf]`.
- The CLI follows the conventions of [readmer]'s `rust/` directory: Clap and
  Clientele, Clientele's standard flags, and sysexits exit statuses.
- The options:
  - `--fill FILE`: placeholder values, from a YAML file.
  - `--set NAME=VALUE`, which repeats: one placeholder value, over any that
    `--fill` gives, so that a script that makes a batch can give each
    document its own values without writing a file for each.
  - `--sign NAME`: sign for that party. `--date YYYY-MM-DD`: the date of
    signing, which is otherwise today's, in the local time zone (as `TZ`
    or the system gives it).
  - `--author NAME` and `--font NAME`. A PDF names no author unless one is
    given.
  - `--check`: list the open placeholders without writing a PDF, and exit
    with 65 (`EX_DATAERR`) if any is open. It warns, without failing,
    about each value from `--fill` that is filled in otherwise than as
    it's written, such as `8800` as `8800.0`, or no value as
    `userdata: 0x0`.
- `ENGROSS_FILL`, `ENGROSS_DATE`, `ENGROSS_AUTHOR`, and `ENGROSS_FONT` give
  the options of the same names. Signing and `--check` have no variables:
  engross loads `.env`, so a variable left there would sign every PDF made
  in that directory.
- Each run reports the document's state on stderr, in one line, such as
  `contract.pdf: draft, 3 open, 2 to sign`.

## Attachments

- A path in a draft's `attach:` front matter is relative to the draft's
  directory, as a link in Markdown is, so that a draft attaches the same
  file wherever engross runs.

## Crate

- The crate has a library target as well as the binary. Most of the code
  lives in the library, so that engross can be used as a crate dependency,
  and the binary is a thin wrapper around it.
- `cli` is a default feature, so that `cargo build` and `cargo install`
  build the binary. A crate that depends on engross can leave it out with
  `default-features = false`.

## Assets

- Engross carries its own copies of the Lua filter, the Typst templates,
  and the fonts that it hands to the programs, in `assets/`. They are
  built into the binary, and written to a temporary directory for the
  programs to read.
- They differ from the existing pipeline's only in their comments and in
  the name of the environment variable that passes placeholder values to
  the filter (`ENGROSS_FILTER_VALUES`). The PDFs are the same.
- The fonts, Liberation Serif and La Belle Aurore, are under the SIL Open
  Font License 1.1 (`assets/fonts/OFL-*.txt`), and `CREDITS.md` credits
  them. They leave engross's own license, the Unlicense, as it is: they're
  assets that the binary carries, and a document can be set in another
  font altogether.

## Reproducibility

Observed on 2026-12-30, with Pandoc 3.13, Typst 0.15.1, and qpdf 12.4.2,
by building synthetic drafts twice with the existing pipeline:

- A PDF that Typst writes is the same, byte for byte, from run to run.
  Neither where the filter, the templates, and the fonts are, nor whether
  Typst reads its markup from stdin or from a file, changes a byte.
- A PDF that qpdf writes differs from run to run in the second element of
  its trailer's `/ID`, which qpdf makes anew each time, from the time.
  Nothing else differs. With qpdf's `--deterministic-id`, which derives
  the ID from the PDF's content, it's the same from run to run.
- So engross passes `--deterministic-id` each time that qpdf writes a PDF,
  as the existing pipeline now does too, and its builds are reproducible:
  the same inputs give the same PDF, byte for byte, each time.
- `--fill` reads an unquoted `yes`, `no`, `on`, `off`, `y`, or `n` (or
  `Yes`, `NO`, and so on) as a boolean, as YAML 1.1 does, not as text, as
  YAML 1.2 does, and fills it in as `true` or `false`. A value can be
  quoted, or given with `--set`, to fill it in as written; `--check` warns
  about it.
- An unquoted whole number in `--fill` is filled in as a decimal, `8800`
  as `8800.0`, since the filter gets numbers as decimals. 0.1.0 keeps
  this, to give the same PDFs; a value can be quoted, or given with
  `--set`, which gives text.
- Besides its input, a PDF depends on the versions of the programs, on the
  fonts installed on the system, and on anything else that goes into it,
  such as a Git revision or the date of signing. A comparison has to hold
  all of these the same.

[readmer]: https://github.com/artob/readmer
