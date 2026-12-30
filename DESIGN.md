# Project Decisions & Considerations

## Command-line interface

- The synopsis is `engross contract.md [-o contract.pdf]`.
- The CLI follows the conventions of [readmer]'s `rust/` directory: Clap and
  Clientele, Clientele's standard flags, and sysexits exit statuses.

[readmer]: https://github.com/artob/readmer
