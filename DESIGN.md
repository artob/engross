# Project Decisions & Considerations

## Objectives

- Engross spins out an existing Markdown-to-PDF pipeline, built on Pandoc
  (with a Lua filter), Typst, and qpdf, into an open-source tool of its
  own.
- Engross makes a single PDF from a single Markdown file. A batch, such as
  one PDF for each row of a table, is for a script around it to make.
- Version 0.0.1 reproduced the existing pipeline for a single document:
  for the same input, engross wrote the same PDF as the existing pipeline
  does, byte for byte (see "Reproducibility"). To that end, it spawned the
  same programs, with the same arguments and inputs. It was what had been
  planned as milestone 0.1.0.
- Since then, engross iterates toward a fully self-contained Rust
  implementation, with no external programs to install, keeping the same
  PDFs where it can. Typst is built in already (see "Typst"), and the
  Markdown is read in Rust (see "Markdown"); `TODO.md` has the step left.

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

## Typst

- Engross builds in Typst as a library, at 0.15.1, the version that the
  existing pipeline runs, in place of the `typst` program. It does what
  that program does with the same options: it looks among the same fonts,
  in the same order (the system's, then those that Typst embeds, then the
  bundled ones), resolves files from the same root (the current
  directory), writes the PDF with the same settings, and reports warnings
  and errors as the program writes them. The PDFs are the same, byte for
  byte.
- A PDF also depends on the versions of the crates that Typst builds on,
  such as the compressor, `zlib-rs`. So `Cargo.lock` resolves them as
  `typst-cli` 0.15.1's own `Cargo.lock` does, which is how the `typst`
  program is built; engross is to be built and installed with `--locked`.
  Only `url` and `anstyle` differ, which engross's other dependencies
  require newer; `spin`, 0.9.9 for 0.9.8, which was yanked; and `time`,
  0.3.55 for 0.3.37, which a crafted input can make exhaust the stack
  (GHSA-r6v5-fh4h-64xc), with the crates that it builds on. None of them
  goes into a PDF: `spin` locks the runtime of Typst's plugins, and `time`
  reads the dates in the theme files of Typst's syntax highlighting.
- Unlike the program, engross reads none of Typst's environment variables,
  such as `TYPST_FONT_PATHS` or `SOURCE_DATE_EPOCH`, and doesn't download
  packages, which none of its templates import.

## Markdown

- Engross reads the Markdown with `comrak` 1.5.0 and writes the Typst
  markup itself, in place of Pandoc and the Lua filter (`src/markdown/`).
  It does what they did: it reads the Markdown into the elements of
  Pandoc's AST that Pandoc's `gfm+smart` gave, runs a port of the filter,
  step for step, over them, and writes them out as Pandoc 3.13's Typst
  writer did, laid out by a port of the part of Pandoc's layout library
  (`doclayout`) that the writer uses, into the template, as Pandoc filled
  it in. The markup is the same, byte for byte, for the sample drafts and
  the drafts of edge cases in `tests/markup/`, which keep the markup that
  Pandoc gave for each; and so are the PDFs.
- comrak reads without smart punctuation, and engross pairs quotes and
  makes dashes and ellipses as Pandoc's reader does (`commonmark-hs`),
  since the writer escapes a straight quote, a second hyphen, and a second
  dot to keep them as written.
- Pandoc reads a table right after a line of text as text, where GFM reads a
  table, and ends a table at a line without a pipe, where GFM reads a row.
  So engross escapes the delimiter row of a table right after text, and
  begins a paragraph at a line without a pipe after a table, before comrak
  reads the Markdown.
- What engross writes otherwise than Pandoc did, where a draft has it:
  - A NOTE alert (`> [!NOTE]`) is a block, as other alerts are. The filter
    took it for a drafting note, and failed.
  - An emoji's name (`:smile:`) and TeX math (`$x^2$`) are text. A price
    such as `$5 or $10` was text to Pandoc too.
  - A quote written as an HTML entity (`&quot;`) pairs with another, and
    hyphens written as entities make a dash. Pandoc kept them as written.
  - `~~~text~~~` is text, where Pandoc struck out `text` between tildes.
  - A line without a pipe after a table in a list or a quote is a row. A
    quote that pairs across emphasis (`"a *b" c*`) pairs otherwise.
  - An image given as a `data:` URI is a path, which Typst can't read,
    where Pandoc gave Typst its bytes.
  - A link whose text has an email address or a URL in it, such as
    `[a@b.co](mailto:a@b.co)`, is one link, as GitHub reads it. Pandoc
    linked the address again, inside it. The page looks the same, but the
    PDF has one link less; and for a `www.` address, Pandoc's inner link
    went to `http://`, whatever the outer one said.
  - An unquoted `yes`, `no`, and the like in the front matter is `true` or
    `false`, as in `--fill` (see "Reproducibility"), where Pandoc kept it
    as written.
- A draft whose field markers are wrong fails with what is wrong with each,
  as the filter wrote it, after the draft's name, where it failed as
  "`pandoc` failed".

## qpdf

- Engross runs `qpdf` to sign a PDF, laying the signatures over its pages,
  and to attach other PDFs, after it strips their white text from qpdf's
  plain form of them, QDF. It repairs the QDF file after that itself
  (`src/qdf.rs`), as qpdf's `fix-qdf` program did: it rewrites the lengths
  of the streams and the cross-reference table, line by line, the same,
  byte for byte, for files without object streams, as engross writes them.
  So only `qpdf` itself has to be installed.
- With the `libqpdf` feature, engross builds in qpdf's library instead,
  from the sources that the `qpdf` crate bundles (`src/qpdf/library.rs`),
  and needs no `qpdf` installed. It runs the same jobs, from the same
  arguments, with qpdf's job API, which the crate doesn't bind but the
  library has, and collects what the program would write to stdout and
  stderr with qpdf's logger API, so that it fails as the program does.
  The library is qpdf 12.4.4, with zlib 1.4, and the program, as tried,
  qpdf 12.4.2, with Apple's zlib 1.2.12: the PDFs are the same, byte for
  byte, signed and with attachments, as are the messages of a failure.
- The `qpdf` program is the default: the library takes a C++20 compiler
  to build, and 21 s to build here, and adds 3.5 MB to the binary, and
  the licenses of qpdf, zlib, and libjpeg (`CREDITS.md`).

## Command-line interface

- The synopsis is `engross contract.md [-o contract.pdf]`.
- The CLI follows the conventions of [readmer]'s `rust/` directory: Clap and
  Clientele, Clientele's standard flags, and sysexits exit statuses.
- The options:
  - `--fill FILE`: placeholder values, from a YAML file. An unquoted
    number is filled in as it's written, `8800` and `1.50`, where the
    existing pipeline fills it in as Lua writes a decimal, `8800.0` and
    `1.5`. A placeholder that the file gives no value (`date of signing:`,
    `~`, or `null`) is left open, where the existing pipeline fills it in
    as `userdata: 0x0`. An empty text (`""`) fills it in with nothing.
  - `--set NAME=VALUE`, which repeats: one placeholder value, over any that
    `--fill` gives, so that a script that makes a batch can give each
    document its own values without writing a file for each.
  - `--sign NAME`: sign for that party. `--date YYYY-MM-DD`: the date of
    signing, which is otherwise today's, in the local time zone (as `TZ`
    or the system gives it). If it signs nothing, since something is open
    or no signature block is for the party to sign, engross writes the PDF
    all the same, unsigned, reports `not signed` or `nothing to sign for
    NAME`, and exits with 65 (`EX_DATAERR`): a script that signs checks
    the exit status, not the report, and must not take the PDF for a
    signed one. It writes the PDF so as not to leave an older one in its
    place. The library reports what came of signing (`Report::signing`)
    without failing, and leaves the decision to its caller. A draft made
    without `--sign` exits with 0, since drafts are what it's for.
  - `--author NAME` and `--font NAME`. A PDF names no author unless one is
    given.
  - `--check`: list the open placeholders without writing a PDF, and exit
    with 65 (`EX_DATAERR`) if any is open. It warns, without failing,
    about each value from `--fill` that is filled in otherwise than as
    it's written, such as `yes` as `true`.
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

## Releases

- A tag of a version, such as `0.0.2`, builds a release, as in [readmer]
  and [edky]: cargo-dist 0.32.0 (`dist-workspace.toml`, and the workflow
  that `dist generate` writes, `.github/workflows/release.yml`) builds an
  archive of the binary for each of five targets, macOS and Linux on ARM
  and x86-64 and Windows on x86-64, with checksums, on a GitHub release.
- A release is self-contained: it's built with the `libqpdf` feature, so
  that it needs nothing installed, and each archive carries `CREDITS.md`
  and the licenses of what the binary builds in, the fonts' and qpdf's.
  Linux and Windows each build on a runner of their own, as libqpdf's C++
  needs. Both macOS targets build on the ARM `macos-15`, whose toolchain
  builds x86-64 as readily: x86-64 took 16 minutes on `macos-15-intel`,
  and held up every release for it, but took 9 there for 0.0.6, against 5
  for ARM, which leaves Windows, at 10 to 12, the slowest. dist 0.32.0
  picks `macos-14` for ARM macOS, which GitHub has retired, and
  `macos-15-intel` for x86-64, so `dist-workspace.toml` picks `macos-15`
  for both.
- A release is published to crates.io too, once its GitHub release is
  made, by a publish job of dist's (`.github/workflows/publish-crates.yml`)
  with trusted publishing: crates.io trusts `release.yml` in this
  repository, which it checks by the workflow's OpenID Connect token, so
  that no crates.io token is stored. A prerelease isn't published.
- A release is published to Homebrew too, in the tap [artob/homebrew-tap]
  (`brew install artob/tap/engross`), which has Edky's and Readmer's
  formulae as well. The formula builds engross from the release's source,
  without the `libqpdf` feature, and depends on Homebrew's qpdf instead,
  as a formula should. The tap builds bottles of it, for `brew` to install
  instead, on macOS 15 on ARM, whose bottles serve later macOS too, and on
  Linux on ARM and x86-64: the platforms of Homebrew's Tier 1. It builds
  none for macOS on x86-64, for which Homebrew builds none either.
- A version asks the tap for itself as soon as it's tagged
  (`.github/workflows/publish-homebrew.yml`), by pushing the tap a branch
  named `bump/engross/VERSION`, with a deploy key of the tap's that the
  `HOMEBREW_TAP_DEPLOY_KEY` secret holds; a deploy key is the only one of
  GitHub's credentials for one repository to push to another that needs
  no personal token. The tap's `bump.yml` then bumps the formula on that
  branch, from the tag's source, and builds and tests its bottles while
  `release.yml` builds the release. Once the GitHub release is published,
  and not before, it publishes the bottles with attestations to GitHub
  Packages and pushes the result to its `master`, so that its `master`
  never has a version without bottles, nor one that failed to release.
  Asked for only once the GitHub release was made, as a publish job of
  dist's, Homebrew had 0.0.5 12 minutes after it; it had 0.0.6 2 minutes
  after, and 16 after the tag, against 30 for 0.0.5 (less a failed
  upload's rerun). A prerelease isn't published.
  The workflow can be run by hand, for a release that the tap missed, as
  can `bump.yml`.
- A failed release runs its failed jobs once more by itself
  (`.github/workflows/retry-release.yml`), as the tap's `bump.yml` does
  (`retry.yml`): most failures pass, as when a runner failed to upload the
  ARM macOS archive of 0.0.5, and a release would otherwise wait for
  someone to notice. A second failure stands.
- The crate holds only what building and testing engross takes, with its
  license, its credits, its changes, and its README (`include` in
  `Cargo.toml`): not the repository's workflows, tooling, or notes, nor
  `DESIGN.md`. What the crate's users need to know belongs in `README.md`.
- The binary that `dist` builds, with its own profile (thin LTO), writes
  the same PDFs, byte for byte, as a release build. `dist` builds from
  `Cargo.lock` as it's committed, and CI builds and tests on Ubuntu and
  Windows with `--locked`, with and without `libqpdf`.

## Agent skill

- `skills/engross/` is an [Agent Skill][agentskills] that teaches an agent
  to install engross, with Homebrew or from the latest release, to write
  drafts in its conventions, and to check, fill in, make, and sign PDFs.
  `SKILL.md` covers installing and running engross; `references/drafts.md`,
  which an agent reads before it writes or edits a draft, the conventions.
- `npx skills add artob/engross` installs it, since the skills CLI finds a
  skill in `skills/` by default, and skill directories that take a GitHub
  repository list it from there. The CLI copies the skill's directory
  alone. A `SKILL.md` at the top of the repository would make the whole
  repository the skill's directory, for the CLI to copy into each install.
  The crate leaves it out.
- The skill is published on [ClawHub] too, as `artob/engross`, by hand:
  0.0.6 with `clawhub skill publish ./skills/engross --version 0.0.6`, and
  each later release with `rake publish:clawhub`. The task publishes the
  version in `Cargo.toml` from its tag's commit, refusing a skill that
  differs from the tag's, and passes what a publish otherwise leaves out:
  the categories and topics, as set on ClawHub, since a publish that
  passes them replaces them, and the skill's GitHub source, which the CLI
  doesn't detect for a skill. ClawHub shows the skill's name as `engross`
  whatever `--name` says (0.1.0 passed `Engross`), seemingly from the
  `name` in `SKILL.md`, which the Agent Skills format keeps lowercase; its
  settings can't change it either. ClawHub licenses each skill it
  publishes under MIT-0, which asks no more of its users than the
  Unlicense does.
- The skill installs engross with the user's approval: with Homebrew, if
  they have it, on a Mac with Apple silicon or on Linux, where the tap has
  bottles, since Homebrew puts engross on the `PATH` and keeps it up to
  date; and otherwise a release's binary, checked against its checksum.
  It names `cargo install` as the other way.
- An agent signs only for a party who has told it to sign for them: a
  signature binds, and `--sign` draws one.
- What the skill says of engross was tried with the 0.0.4 release: each
  command, report, exit status, and convention that it names. Its
  installation with Homebrew, and `--sign` exiting with 65 when it signs
  nothing, were tried with the 0.0.5 release, the first to have either;
  0.0.4 exits with 0 then, so the skill has an agent check the report as
  well, which holds with both.

## README

- `README.md` is rendered with [Readmer][readmer], as readmer's and edky's
  are: `make README.md` renders `.config/readmer/README.md.liquid`, so the
  template is what to edit.
- Its top departs from theirs: the logo, centered, with the name in white
  on a dark background (a `<picture>` that asks `prefers-color-scheme`);
  a tagline; the badges; links to the sections; and a picture of the
  example draft beside the page that engross signs of it, with the command
  between them. It links the images from GitHub, since the crate leaves
  them out.
- The transcripts that it shows, of `engross` on the example in
  `etc/examples/`, and the pictures come from `rake codegen`, which takes
  `engross`, Poppler's `pdftoppm`, and `typst`. `.config/readmer/hero.typ`
  draws the top picture from the draft, in an excerpt that it wraps again
  to fit, the picture of its signed page, and the command's transcript,
  with Typst's fonts and engross's alone, so that it's the same
  everywhere. The PDFs that it makes of the example, `agreement.pdf` and
  `signed.pdf`, are kept with it: engross writes them the same, byte for
  byte, each time, so they change only when what it writes does. They
  record the Git revision of `agreement.md`, so `rake codegen` runs after
  a change to it is committed, and its PDFs are committed after that.
- crates.io shows the README too (`readme` in `Cargo.toml`), so it covers
  what the crate's users need: installing, the draft conventions, and the
  feature flags.

## Logo

- The logo, in `etc/logo/`, is a company seal with a handwritten "e" at its
  center, "ENGROSS" across the top, and "MARKDOWN · PDF" across the bottom,
  in the ink of engross's signatures, rgb(7%, 13%, 40%). Its lettering is
  drawn from the fonts that engross sets documents in: La Belle Aurore, its
  signature hand, for the "e", and Liberation Serif Bold for the rest. The
  OFL allows using them in a logo.
- Its angles, clockwise from the top: the edge has 48 scallops, 7.5° wide,
  which meet at 0°, 7.5°, 15°, and so on. "ENGROSS" spans 57° on either
  side of 0°, from 303° to 57°, and "MARKDOWN · PDF" as much on either side
  of 180°, from 123° to 237°: each is spaced out to span it. A dot at 90°
  and another at 270° stand between them, 33° from each.
- `etc/logo/logo.py` draws it with fontTools, which sets out its radii and
  sizes too, and renders it with librsvg's `rsvg-convert`: `python3
  etc/logo/logo.py` writes all of the files. `logo.svg` is the seal.
  `logo-horizontal.svg` sets the name beside it, in capitals, as a
  document's title is set, and `logo-horizontal-white.svg` sets the name in
  white, for a dark background. The SVGs are shapes alone, without text or
  fonts, so they look the same everywhere. The PNGs are of the seal at 32
  to 1024 pixels square, and of the others at 128 and 256 pixels high.

## Assets

- Engross carries its own copies of the Typst templates and the fonts, in
  `etc/assets/`. They are built into the binary. The document template goes
  into the markup; the signature template and the fonts are written to a
  temporary directory for Typst to read.
- The templates differ from the existing pipeline's only in their
  comments. The PDFs are the same.
- The fonts, Liberation Serif and La Belle Aurore, are under the SIL Open
  Font License 1.1 (`etc/assets/fonts/OFL-*.txt`), and `CREDITS.md` credits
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
- Besides its input, a PDF depends on the versions of the programs and of
  the crates that engross is built with (see "Typst"), on the fonts
  installed on the system, and on anything else that goes into it, such
  as a Git revision or the date of signing. A comparison has to hold all
  of these the same.

## Evaluated crates

Evaluated on 2026-12-31, for what were then the two steps left in
`TODO.md`. The first was taken with comrak (see "Markdown"); which way to
take the second is still open.

### Parsers for the Markdown

- Six parsers were tried: Sätteri, comrak, and pulldown-cmark, and the
  others of note that crates.io has, by downloads, for Markdown,
  CommonMark, and GFM: `markdown` (markdown-rs), `markdown-it`, and
  `markdown-ppp`. `tree-sitter-md`, a grammar for editors, says not to use
  it where correctness matters.
- Each read the seven sample drafts, and a draft of edge cases (quotes,
  a table, a footnote, a hard line break, strikethrough, a bare URL, and a
  task list), and was compared with Pandoc (`gfm+smart`) by their HTML,
  once its style was made the same.
- All but markdown-ppp read the sample drafts as Pandoc does: the same
  blocks, inlines, and text (markdown-it once their front matter was taken
  off, which it doesn't read). Without smart punctuation, Sätteri, comrak,
  pulldown-cmark, and markdown-rs read the edge cases as Pandoc does too,
  except that pulldown-cmark doesn't link a bare URL. With it, Sätteri and
  comrak close the quote in `5' 10"` where Pandoc and pulldown-cmark open
  one.
- Smart punctuation matters less than it seems: Pandoc's Typst writer gives
  back its quotes, apostrophes, and dashes as `"`, `'`, `--`, and `---`,
  for Typst to set; only `…` and an unmatched quote stay characters. So a
  writer could parse without it and pass these on as written. Pandoc's
  escaping of the rest of Typst's markup would still have to be matched.
- `satteri-parser` 0.1.1 (MIT), Sätteri's parser, reads GFM, footnotes,
  YAML front matter, and smart punctuation into a tree, with source
  positions. With `default-features = false`, it leaves out MDX and its
  JavaScript crates, and comes to 27 crates, itself included. Its Rust API
  is low-level: nodes are type bytes and encoded data in an arena, read
  with `satteri-ast`'s codecs or `satteri-plugin-api`'s visitors. The
  project is made for JavaScript (npm, Vite, MDX). The parser first came
  out on 2026-12-21, and its sibling crates have had 14 to 35 releases
  since April 2026, so its API is likely to change.
- `comrak` 1.5.0 (BSD-2-Clause) is a port of GitHub's own parser,
  `cmark-gfm`, and passes all of the CommonMark and GFM specs' examples.
  It reads GFM, footnotes, front matter, and smart punctuation into a tree
  of typed nodes, with source positions, which can be edited in place
  (nodes moved, inserted, and detached), as the Lua filter edits Pandoc's.
  With `default-features = false`, it comes to 17 crates. It has had 113
  releases since 2017, the latest on 2026-12-28.
- `pulldown-cmark` 0.13.6 (MIT), by far the most downloaded, gives a stream
  of events, with source offsets, not a tree, so engross would build a
  tree of its own to do what the filter does. It reads GFM's tables,
  strikethrough, and task lists, footnotes, YAML front matter, and smart
  punctuation, but not GFM's autolinks of bare URLs. It comes to 5 crates,
  and has had 57 releases since 2015.
- `markdown` 1.0.0 (MIT), markdown-rs, from the author of JavaScript's
  micromark and mdast, follows CommonMark and GFM to the letter, by its own
  account, and reads front matter, but has no smart punctuation, which a
  writer wouldn't need (see above). It gives an mdast tree of plain Rust
  values, typed and with source positions, to edit as any other. It comes
  to 2 crates. But it hasn't had a commit since 1.0.0, on 2025-04-23,
  while 111 issues and pull requests are open, reports of panics among
  them.
- `markdown-it` 0.6.1 (MIT), a port of JavaScript's markdown-it, is made
  of plugins, CommonMark's own among them, and gives a tree with source
  positions. Its own plugins read tables, strikethrough, and bare URLs,
  but not footnotes, task lists, or front matter, which other crates add.
  With only its `linkify` feature, it comes to 37 crates. Its last release
  was on 2024-07-07.
- `markdown-ppp` 2.12.0 (MIT) doesn't claim to follow CommonMark, and
  doesn't: it drops a bracketed text that no link definition matches,
  such as `[purchaser name]`, so it would drop every open placeholder.

### Ferrodoc, a Pandoc in Rust

- `ferrodoc` 1.0.1 (MIT or Apache-2.0) does part of what Pandoc does, in
  Rust crates: `ferrodoc-ast` has Pandoc's AST, and its JSON;
  `ferrodoc-markdown` reads CommonMark, GFM, and Pandoc's Markdown into
  it, with comrak; and others read and write HTML, DOCX, LaTeX, and more,
  checked against Pandoc 3.8.2.1. It has no Typst writer, and no Lua
  filters, for which it offers its JSON instead.
- Its GFM reader gave the same AST as Pandoc's `-f gfm`, node for node,
  for each of the seven sample drafts and the draft of edge cases, once
  their front matter was taken off, which it doesn't read (engross reads
  front matter itself). On purpose, it reads seven cases as GitHub does
  where Pandoc doesn't, two of which a contract could have: a table right
  after a line of text, which Pandoc reads as text, and a line right after
  a table, which it reads as a row where Pandoc reads a paragraph.
- Its GFM reader has no smart punctuation; only its reader of Pandoc's
  Markdown pairs quotes into `Quoted`, as `+smart` does. That matters to a
  port of Pandoc's Typst writer, which, without smart punctuation, escapes
  quotes, apostrophes, dashes, and ellipses (`\"`, `\'`, `-\-`, `.\.\.`)
  to keep them as written.
- With it, engross could keep Pandoc's shape throughout: the Lua filter
  rewritten over the same AST, a Typst writer after Pandoc's, and each
  step checked against Pandoc's own AST, as JSON, as this evaluation did.
- It comes to 42 crates, comrak 0.54 among them, a major version behind
  comrak's 1.5.0. It's the work of one author: 379 commits from 2026-08-15
  to 2026-10-05 and none since, with 1.0.1 on 2026-09-02, and about 7,000
  downloads.

### pdf-writer and hayro, for the PDFs

- Both are in engross's build already: Typst writes PDFs with krilla, which
  writes with `pdf-writer` 0.15 and embeds a PDF image's pages with
  `hayro-write` 0.7, and `typst-svg` renders PDF images with `hayro` 0.7.
  The latest are `pdf-writer` 0.16 and `hayro` 0.10; since `Cargo.lock`
  keeps Typst's versions (see "Typst"), a newer one would be a second copy.
- `pdf-writer` (MIT or Apache-2.0) only writes: it builds a new PDF object
  by object, with the object numbers and file ID that its caller gives, so
  its output is reproducible by construction. It can't read a PDF.
- `hayro` (Apache-2.0 or MIT) only reads: `hayro-syntax` parses a PDF and
  its content streams, without editing them, and `hayro` renders pages to
  pixels. `hayro-write`, which copies a page into a new PDF, says it's
  internal, not meant for other crates; it copies a page's content and
  resources, recompressed, but not its annotations, such as links.
- So doing what qpdf does in Rust would take code of engross's own over
  both. Counting pages and finding white text in content streams are easy
  with `hayro-syntax`; joining and overlaying PDFs mean writing them anew,
  or appending an update, and carrying over what `hayro-write` leaves out,
  such as Typst's links and tagging.
- Another way leaves the PDF code to Typst, which places a PDF's page as an
  image (`image("file.pdf", page: 2)`), embedded with `hayro-write` as
  vectors, not pixels. The template could attach pages that way, and set
  signatures in the same compile, instead of overlaying them. Attached
  pages would still need their white text stripped before Typst reads
  them, and would lose their links.
- Either way, the PDFs stop matching the existing pipeline's once qpdf
  goes: its way of writing a PDF, down to the order of objects and the
  deterministic `/ID`, isn't one to reproduce. `hayro` can compare what
  bytes no longer can. It rendered every page of the ten sample PDFs, the
  signatures too, in under 8 ms a page at twice their size. A PDF that
  qpdf wrote again, 69,247 bytes to 63,083, rendered the same, pixel for
  pixel, and two different documents didn't.

### qpdf, the crate

- `qpdf` 0.4.0 (MIT or Apache-2.0) binds qpdf's C API (`qpdf-c.h`), with
  `qpdf-sys`. With its `vendored` feature, it compiles qpdf 12.4.4, zlib,
  and libjpeg from bundled sources, as C and C++20, into the binary;
  without it, it links the system's libqpdf, which `pkg-config` finds. It
  has had 21 releases since 2022, the latest on 2026-12-26, from one
  maintainer, and has about 82,000 downloads and three dependent crates.
- Its API reads and writes PDFs, counts, adds, and removes pages, copies
  objects from one PDF into another, and replaces stream data, and its
  writer can derive the document ID from the content. But of what engross
  asks of the `qpdf` program, it has only the page count: no overlay, no
  page ranges, no QDF mode, no coalescing of content streams. Those are in
  qpdf's job API (`qpdfjob-c.h`), the C form of the program's arguments,
  which the bundled library compiles but the crate doesn't bind; engross
  would declare it itself.
- Through that job API, in the same process, with the program's arguments
  as engross gives them, the library wrote each of the 13 PDFs that the
  program wrote for the sample drafts, signed and with attachments, the
  same, byte for byte, in under 7 ms each. The program was 12.4.2, linked
  with Apple's zlib 1.2.12; the library is 12.4.4, with zlib 1.4.
- `fix-qdf`, which repairs the QDF file after engross strips white text
  from it, is a program of qpdf's, in neither the library nor the crate.
  Read unrepaired, the one file that needed it came out otherwise. It's
  462 lines of C++; with object streams disabled, as engross writes the
  file, only its rewriting of stream lengths and of the cross-reference
  table applies, which engross has since ported (see "qpdf").
- The costs: building engross would need a C++20 compiler, where it needs
  only a C toolchain now, for the assembly of `psm`, which Typst builds on.
  The bundled sources are 14 MB, and took 21 s to build here. The crate adds
  two crates to the binary, and its build dependencies, `bindgen` among
  them, which runs, and needs libclang, on targets that the crate has no
  bindings made for, such as musl. libqpdf and its libraries add about 3.5
  MB to the binary's 61 MB. qpdf's Apache License, and zlib's, libjpeg's
  (whose binaries must credit the Independent JPEG Group), and sphlib's
  licenses, would go into `CREDITS.md`. The library writes its messages to
  stderr unless it's given a logger, from `qpdflogger-c.h`, which the crate
  doesn't bind either; its C API catches C++'s exceptions before they reach
  Rust.

[readmer]: https://github.com/artob/readmer
[edky]: https://github.com/artob/edky
[artob/homebrew-tap]: https://github.com/artob/homebrew-tap
[agentskills]: https://agentskills.io/
[ClawHub]: https://clawhub.ai/artob/skills/engross
