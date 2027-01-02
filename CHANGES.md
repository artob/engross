# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.0 - 2027-01-01
### Added
- Agent skill on ClawHub, for `clawhub install engross`
### Changed
- Agent skill's examples name the party who signs with an e-signature
  service from a placeholder, rather than leaving `{{name}}` to the service

## 0.0.6 - 2027-01-01
### Changed
- Publish releases sooner: the x86-64 macOS archive builds on ARM macOS,
  and Homebrew's bottles build while the release does

## 0.0.5 - 2027-01-01
### Added
- Publish releases to Homebrew, for `brew install artob/tap/engross`
- Agent skill, for `npx skills add artob/engross`
### Changed
- Exit with 65 when `--sign` signs nothing, with something open or no
  signature block for the party, rather than with 0

## 0.0.4 - 2026-12-31
### Added
- Publish releases to crates.io, for `cargo install --locked engross`
### Security
- Update `time` to 0.3.55, for GHSA-r6v5-fh4h-64xc

## 0.0.3 - 2026-12-31
### Added
- Release archives for macOS, Linux, and Windows, with qpdf built in
### Fixed
- Build the ARM macOS archive, which failed in 0.0.2

## 0.0.2 - 2026-12-31
### Added
- `libqpdf` feature, to build in qpdf's library in place of `qpdf`
- `engross --check` warnings of values not filled in as written
### Changed
- Build in Typst, in place of running `typst`
- Read the Markdown with Comrak, in place of running `pandoc`
- Repair QDF files in Rust, in place of running `fix-qdf`
### Fixed
- Fill in unquoted numbers as written, `1.50` rather than `1.5`
- Leave placeholders without a value open
- Escape quotes and backslashes in `--author` and `--font`

## 0.0.1 - 2026-12-30
### Added
- `engross draft.md [-o draft.pdf]`, in the style of company paperwork
- `engross --check`, to list the open placeholders
- `engross --fill` and `--set`, to fill in placeholders
- `engross --sign` and `--date`, to sign for a party
- `engross --author` and `--font`
- Draft marking, while placeholders are open
- Fields for e-signature services, such as `{{signature}}`
- Attachments of other PDFs, with `attach` in the front matter
- Reproducible PDFs, byte for byte

## 0.0.0 - 2026-12-30 [YANKED]
