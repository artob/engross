# Project Decisions & Considerations

## Objectives

- Engross spins out an existing Markdown-to-PDF pipeline, built on Pandoc
  (with a Lua filter), Typst, and qpdf, into an open-source tool of its
  own.
- Engross makes a single PDF from a single Markdown file. A batch, such as
  one PDF for each row of a table, is for a script around it to make.
- Milestone 0.1.0 reproduces the existing pipeline for a single document:
  for the same input, engross writes the same PDF as the existing pipeline
  does, byte for byte where possible (see "Reproducibility"). To that end,
  0.1.0 spawns the same programs, with the same arguments and inputs.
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
- Engross spawns qpdf as the existing pipeline does. So a PDF that qpdf
  writes, such as one that is signed or has attachments, is compared
  without the second element of its `/ID` (see "Reproducibility"). Every
  other PDF matches byte for byte.

## Command-line interface

- The synopsis is `engross contract.md [-o contract.pdf]`.
- The CLI follows the conventions of [readmer]'s `rust/` directory: Clap and
  Clientele, Clientele's standard flags, and sysexits exit statuses.
- Options such as the author can also be given in environment variables.
- A PDF names no author unless one is given.

## Crate

- The crate has a library target as well as the binary. Most of the code
  lives in the library, so that engross can be used as a crate dependency,
  and the binary is a thin wrapper around it.
- `cli` is a default feature, so that `cargo build` and `cargo install`
  build the binary. A crate that depends on engross can leave it out with
  `default-features = false`.

## Assets

- Engross carries its own copies of the Lua filter, the Typst templates,
  and the fonts that it hands to the programs. They are built into the
  binary, and written to a temporary directory for the programs to read.

## Reproducibility

Observed on 2026-12-30, with Pandoc 3.13, Typst 0.15.1, and qpdf 12.4.2,
by building synthetic drafts twice with the existing pipeline:

- A PDF that Typst writes is the same, byte for byte, from run to run.
  Neither where the filter, the templates, and the fonts are, nor whether
  Typst reads its markup from stdin or from a file, changes a byte.
- A PDF that qpdf writes differs from run to run in the second element of
  its trailer's `/ID`, which qpdf makes anew each time. Nothing else
  differs. With qpdf's `--deterministic-id`, it's the same from run to
  run.
- Besides its input, a PDF depends on the versions of the programs, on the
  fonts installed on the system, and on anything else that goes into it,
  such as a Git revision or the date of signing. A comparison has to hold
  all of these the same.

## Open questions

1. The options for the inputs besides the Markdown file and the output,
   and the names of their environment variables: placeholder values from
   a YAML file; signing for a named party, on a given date; the author;
   the font; and listing what is still open. A script that makes a batch
   has to be able to give each document its own placeholder values. A
   proposal: `--fill`, `--sign`, `--date`, `--author`, `--font`, and
   `--check`, with `ENGROSS_AUTHOR` and the like as the variables.

[readmer]: https://github.com/artob/readmer
