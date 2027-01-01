# Credits

Engross builds the fonts below into its binary, and hands them to Typst.
They keep their own licenses, which aren't engross's: engross itself is in
the public domain (see `UNLICENSE`), and a document can be set in another
font altogether. Built with the `libqpdf` feature, it also builds in qpdf's
library, and the libraries that qpdf builds on, with licenses of their own
too.

## Liberation Serif

- Files: `etc/assets/fonts/LiberationSerif-*.ttf` (Regular, Bold, Italic, and
  Bold Italic), version 2.1.5.
- Digitized data copyright (c) 2010 Google Corporation, with Reserved Font
  Arimo, Tinos, and Cousine. Copyright (c) 2012 Red Hat, Inc., with
  Reserved Font Name Liberation. Designed by Steve Matteson, of Ascender
  Corporation.
- License: SIL Open Font License 1.1, in `etc/assets/fonts/OFL-Liberation.txt`.
- Source: [liberationfonts/liberation-fonts].
- Use: a document is set in it where Times New Roman isn't installed,
  since it's as wide, letter for letter, or where `--font` asks for it.

## La Belle Aurore

- File: `etc/assets/fonts/LaBelleAurore.ttf`, version 1.001.
- Copyright (c) 2010, Kimberly Geswein.
- License: SIL Open Font License 1.1, in
  `etc/assets/fonts/OFL-LaBelleAurore.txt`.
- Source: [Google Fonts].
- Use: the handwriting of a signature that `--sign` draws.

## qpdf, with the `libqpdf` feature

- Sources: those that the `qpdf-sys` crate 0.4.0 bundles, of qpdf 12.4.4,
  zlib 1.4, and libjpeg 9f, which the binary builds in only with the
  `libqpdf` feature.
- qpdf: copyright (c) 2005-2021 Jay Berkenbilt, 2022-2026 Jay Berkenbilt
  and Manfred Holger, under the Apache License 2.0, in
  `etc/assets/qpdf/LICENSE.txt`, with qpdf's notice in
  `etc/assets/qpdf/NOTICE.md` (in a release's archive, in `qpdf/`). Its
  SHA-2 code comes from sphlib 3.0, copyright (c) 2007-2011 Projet RNRT
  SAPHIR, under an MIT license, which the notice has; its AES code, from
  Philip J. Erdelsky, is in the public domain.
- zlib: copyright (C) 1995-2026 Jean-loup Gailly and Mark Adler, under
  the zlib License.
- libjpeg: this software is based in part on the work of the Independent
  JPEG Group. Copyright (C) 1991-2024 Thomas G. Lane and Guido Vollbeding,
  under the IJG's license.
- Source: [qpdf/qpdf], by way of [ancwrd1/qpdf-rs].
- Use: signing a PDF and attaching others to it, in place of the `qpdf`
  program.

[liberationfonts/liberation-fonts]: https://github.com/liberationfonts/liberation-fonts
[Google Fonts]: https://fonts.google.com/specimen/La+Belle+Aurore
[qpdf/qpdf]: https://github.com/qpdf/qpdf
[ancwrd1/qpdf-rs]: https://github.com/ancwrd1/qpdf-rs
