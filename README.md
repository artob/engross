<div align="center">

<a href="https://github.com/artob/engross#readme"><picture>
<source media="(prefers-color-scheme: dark)" srcset="https://github.com/artob/engross/raw/master/etc/logo/logo-horizontal-white.svg"/>
<img width="440" alt="Engross" src="https://github.com/artob/engross/raw/master/etc/logo/logo-horizontal.svg"/>
</picture></a>

### Legal paperwork from Markdown, ready to sign

Agreements, NDAs, board consents, offer letters, and stock certificates,<br/>
typeset as standard US company paperwork, akin to Stripe Atlas's

[![License](https://img.shields.io/badge/license-Public%20Domain-blue.svg)](https://unlicense.org)
[![Compatibility](https://img.shields.io/badge/rust-1.100%2B-blue)](https://endoflife.date/rust)
[![Package on Crates.io](https://img.shields.io/crates/v/engross)](https://crates.io/crates/engross)
[![Documentation](https://img.shields.io/docsrs/engross?label=docs.rs)](https://docs.rs/engross)
[![Agent Skill on skills.sh](https://skills.sh/b/artob/engross)](https://skills.sh/artob/engross)
[![CI](https://github.com/artob/engross/actions/workflows/rust.yaml/badge.svg)](https://github.com/artob/engross/actions/workflows/rust.yaml)

**[Features](#-features)** &nbsp;·&nbsp;
**[Installation](#%EF%B8%8F-installation)** &nbsp;·&nbsp;
**[Examples](#-examples)** &nbsp;·&nbsp;
**[Reference](#-reference)** &nbsp;·&nbsp;
**[Development](#%E2%80%8D-development)**

<br/>

<img width="100%" alt="A Markdown draft of a consulting agreement, and the first page of the PDF that engross makes of it, signed for Ada Lovelace, with the command that makes it" src="https://github.com/artob/engross/raw/master/.config/readmer/hero.png"/>

</div>

## ✨ Features

- Available both as the command-line tool [`engross`] and a Rust library.
- Lays out a Markdown draft as standard US company paperwork.
- Fills in `[bracketed]` placeholders, and marks the PDF as a draft until then.
- Signs for a party in handwriting, or leaves fields for e-signature services.
- Attaches other PDFs after the document's own pages, such as exhibits.
- Writes the same PDF, byte for byte, from the same draft, every time.
- Self-contained: [Typst] is built in, as is [qpdf] in the release binaries.
- Comes with an [agent skill] for Claude Code, Codex, Cursor, and others.
- Cuts red tape: 100% free and unencumbered public domain software.

## 🛠️ Prerequisites

- No prerequisites for the [release binaries](#downloading-release-tarballs)
- To build from source: [Rust] 1.100+ and a C toolchain,
  and a C++20 compiler for the `libqpdf` feature
- To sign or attach, if built without the `libqpdf` feature: [qpdf]

## ⬇️ Installation

### Installation of the Agent Skill

#### Installation via [skills]

```bash
npx skills add artob/engross
```

<details>
<summary>Installation via GitHub CLI</summary>

#### Installation via [GitHub CLI]

```bash
gh skill install artob/engross engross
```
</details>

<details>
<summary>Installation via ClawHub</summary>

#### Installation via [ClawHub]

```bash
clawhub install engross
```
</details>

<details>
<summary>Installation via OpenClaw</summary>

#### Installation via [OpenClaw]

```bash
openclaw skills install @artob/engross
```
</details>

### Installation of the CLI

#### Installation via [Homebrew]

```bash
brew install artob/tap/engross
```

<details>
<summary>Installation via Cargo Binstall</summary>

#### Installation via [Cargo Binstall]

```bash
cargo binstall -y engross
```
</details>

<details>
<summary>Installation via Cargo</summary>

#### Installation via [Cargo]

```bash
cargo install engross --locked
```

Built so, `engross` runs the `qpdf` program to sign and attach, unless it's
built with qpdf's library in it:

```bash
cargo install engross --locked --features=libqpdf
```
</details>

<details>
<summary>Installation via mise</summary>

#### Installation via [mise]

```bash
mise use -g github:artob/engross
```
</details>

<details>
<summary>Downloading Release Tarballs</summary>

#### Downloading Release Tarballs

```bash
wget https://github.com/artob/engross/releases/download/0.1.0/engross-aarch64-apple-darwin.tar.xz
wget https://github.com/artob/engross/releases/download/0.1.0/engross-aarch64-unknown-linux-gnu.tar.xz
wget https://github.com/artob/engross/releases/download/0.1.0/engross-x86_64-apple-darwin.tar.xz
wget https://github.com/artob/engross/releases/download/0.1.0/engross-x86_64-pc-windows-msvc.zip
wget https://github.com/artob/engross/releases/download/0.1.0/engross-x86_64-unknown-linux-gnu.tar.xz
```
</details>

### Installation of the Rust Library

<details>
<summary>Installation from Crates.io</summary>

#### Installation from [Crates.io]

```bash
cargo add engross
```
</details>

<details>
<summary>Installation from GitHub</summary>

#### Installation from [GitHub]

```bash
cargo add engross --git https://github.com/artob/engross.git
```
</details>

<details>
<summary>Configuration in <code>Cargo.toml</code></summary>

#### Configuration in `Cargo.toml`

Enable all default features:

```toml
[dependencies]
engross = { version = "0" }
```

Enable only specific features:

```toml
[dependencies]
engross = { version = "0", default-features = false, features = ["libqpdf"] }
```
</details>

## 👉 Examples

### Writing a Draft

A draft is Markdown, with a [few conventions](#draft-conventions) for the
parts of a legal document:

```shellsession
$ cat agreement.md
# Consulting Agreement

This Consulting Agreement (the "Agreement") is made as of [effective date]
between The Poetical Science Company, a Delaware corporation (the
"Company"), and [consultant name] (the "Consultant").

## Article 1: Services

1.1 Services. The Consultant performs the services described in Exhibit A
(the "Services"), for up to [monthly hours] hours a month.

1.2 Fees. The Company pays the Consultant $150 an hour, within 30 days of
each monthly invoice.

1.3 Expenses. The Company reimburses expenses that it approves in advance.

## Article 2: Term and Termination

2.1 Term. This Agreement continues until either party terminates it.

2.2 Termination. Either party may terminate this Agreement on 14 days' notice.

## Article 3: General

3.1 Confidentiality. The Consultant keeps the Company's information
confidential, during this Agreement and for three years after.

3.2 Work Product. The Company owns the work product of the Services.

3.3 Governing Law. The laws of the State of Delaware govern this Agreement.

In Witness Whereof, the parties have signed this Agreement.

**THE POETICAL SCIENCE COMPANY**

Signature: [signature]\
Name: Ada Lovelace\
Title: Chief Executive Officer\
Date: [date]

**CONSULTANT**

Signature: {{signature}}\
Name: [consultant name]\
Date: {{date}}

## Exhibit A: Services

A review of the architecture of the Company's software.
```

### Checking the Placeholders

Each `[bracketed phrase]` is a placeholder. Until each is filled in, the PDF
is marked as a draft, and `engross --check` lists them:

```shellsession
$ engross --check agreement.md
agreement.md: 3 open
  [effective date]
  [consultant name]
  [monthly hours]
engross: error: `agreement.md` has 3 open placeholders
```

### Filling In the Placeholders

A YAML file gives the placeholders their values, or `--set` gives them one
at a time, such as `--set "consultant name=Grace Hopper"`:

```shellsession
$ cat values.yaml
effective date: December 10, 2026
consultant name: Grace Hopper
monthly hours: 20
$ engross --fill values.yaml agreement.md
agreement.pdf: nothing open, 2 to sign
```

### Signing for a Party

`--sign` signs the signature block whose `Name:` is the party's, and dates
it. The consultant signs with an e-signature service, which fills in the
fields that the draft marks:

```shellsession
$ engross --fill values.yaml --sign "Ada Lovelace" --date 2026-12-10 agreement.md -o signed.pdf
signed.pdf: nothing open, 2 to sign, signed for Ada Lovelace on December 10, 2026
```

### Using the Rust Library

```rust
use engross::{Options, Values, typeset};
use std::path::Path;

fn main() -> Result<(), engross::Error> {
    let mut options = Options::default();
    options.values = Values::from_yaml_file(Path::new("values.yaml"))?;
    options.signer = Some("Ada Lovelace".into());

    let report = typeset(Path::new("agreement.md"), Path::new("signed.pdf"), &options)?;
    println!("{report}"); // nothing open, 2 to sign, signed for Ada Lovelace on ...
    Ok(())
}
```

## 📚 Reference

[docs.rs/engross](https://docs.rs/engross)

### Command-Line Interface

```shellsession
$ engross
Engross converts Markdown into legal PDFs

Usage: engross [OPTIONS] [INPUT]

Arguments:
  [INPUT]  The Markdown file to convert

Options:
      --color <COLOR>      Set the color output mode [default: auto] [possible values: auto, always,
                           never]
  -d, --debug              Enable debugging output
      --license            Show license information
  -v, --verbose...         Enable verbose output (may be repeated for more verbosity)
  -V, --version            Print version information
  -o, --output <OUTPUT>    The PDF file to write [default: the input file with a .pdf extension]
      --check              List the open placeholders without writing a PDF, and fail if any is open
      --fill <FILE>        A YAML file of values to fill in placeholders with, such as `date of
                           signing: December 31, 2026` [env: ENGROSS_FILL=]
      --set <NAME=VALUE>   A value to fill in a placeholder with, over any that --fill gives, such
                           as `--set "date of signing=December 31, 2026"`
      --sign <NAME>        Sign the document for this party, as the "Name:" of its signature block
                           gives it
      --date <YYYY-MM-DD>  The date of signing [default: today, in the local time zone] [env:
                           ENGROSS_DATE=]
      --author <NAME>      The author of the document, for the PDF's metadata [default: none] [env:
                           ENGROSS_AUTHOR=]
      --font <NAME>        The font to set the document in [default: Times New Roman, or else the
                           bundled Liberation Serif] [env: ENGROSS_FONT=]
  -h, --help               Print help (see more with '--help')
```

### Draft Conventions

| In the Markdown draft | Makes in the PDF |
| --------------------- | ---------------- |
| `# Consulting Agreement` | The title, centered, in capitals |
| `## Article 1: Services` | An article, its label centered over its title |
| `## Exhibit A: Services` | An exhibit, on a new page (also `Schedule`, `Annex`, etc.) |
| `1.1 Services.` at a paragraph's start | A numbered clause (also `(a)`, `(1)`, `(i)`, and `A.`) |
| `Whereas,` at a paragraph's start | A lead-in in bold (also `Resolved,`, etc.) |
| `[effective date]` | A placeholder, which a value fills in, or which stays open |
| A paragraph that is only a placeholder | A drafting note, which stays open |
| `Signature: [signature]`, then `Name:` and other lines | A signature block, to sign on paper or with `--sign` |
| `{{signature}}`, `{{initials}}`, `{{name}}`, `{{date}}` | Fields for an e-signature service |
| `<!-- pagebreak -->` | A page break |
| `attach: [exhibit.pdf]` in the front matter | Other PDFs, after the document's own pages |

Numbered clauses and lead-ins are set as such in a draft with a signature
block, or with `style: formal` in its front matter. The [agent skill's
reference] covers each of these conventions in full.

### Feature Flags

| Feature | Summary |
| ------- | ------- |
| `cli` | The `engross` command-line program (a default feature) |
| `libqpdf` | qpdf's library, built in, in place of the `qpdf` program (requires a C++20 compiler) |

## 👨‍💻 Development

```bash
git clone https://github.com/artob/engross.git
```

---

[![Share on X](https://img.shields.io/badge/share%20on-x-03A9F4?logo=x)](https://x.com/intent/post?url=https%3A%2F%2Fgithub.com%2Fartob%2Fengross&text=Engross)
[![Share on Reddit](https://img.shields.io/badge/share%20on-reddit-red?logo=reddit)](https://reddit.com/submit?url=https%3A%2F%2Fgithub.com%2Fartob%2Fengross&title=Engross)
[![Share on Hacker News](https://img.shields.io/badge/share%20on-hn-orange?logo=ycombinator)](https://news.ycombinator.com/submitlink?u=https%3A%2F%2Fgithub.com%2Fartob%2Fengross&t=Engross)
[![Share on Facebook](https://img.shields.io/badge/share%20on-fb-1976D2?logo=facebook)](https://www.facebook.com/sharer/sharer.php?u=https%3A%2F%2Fgithub.com%2Fartob%2Fengross)
[![Share on LinkedIn](https://img.shields.io/badge/share%20on-linkedin-3949AB?logo=linkedin)](https://www.linkedin.com/sharing/share-offsite/?url=https%3A%2F%2Fgithub.com%2Fartob%2Fengross)

[`engross`]: https://github.com/artob/engross#command-line-interface
[agent skill]: https://github.com/artob/engross/tree/master/skills/engross
[agent skill's reference]: https://github.com/artob/engross/blob/master/skills/engross/references/drafts.md

[Crates.io]: https://crates.io/crates/engross
[GitHub]: https://github.com/artob/engross

[Cargo]: https://rustup.rs
[Cargo Binstall]: https://crates.io/crates/cargo-binstall
[ClawHub]: https://clawhub.ai
[GitHub CLI]: https://cli.github.com
[Homebrew]: https://brew.sh
[OpenClaw]: https://openclaw.ai
[Rust]: https://rust-lang.org
[Typst]: https://typst.app
[mise]: https://mise.jdx.dev
[qpdf]: https://qpdf.sourceforge.io
[skills]: https://skills.sh
