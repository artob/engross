// This is free and unencumbered software released into the public domain.

//! Lays PDFs over each other, with qpdf.

use crate::{Error, program};
use std::{path::Path, process::Command};

/// Returns how many pages the PDF file `pdf` has.
pub(crate) fn pages(pdf: &Path) -> Result<usize, Error> {
    let output = program::run(
        "qpdf",
        Command::new("qpdf").arg("--show-npages").arg(pdf),
        None,
    )?;
    Ok(String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .unwrap_or_default())
}

/// Lays the pages of `overlay` over those of `pdf`, page by page, as the
/// PDF file `output`.
pub(crate) fn overlay(pdf: &Path, overlay: &Path, output: &Path) -> Result<(), Error> {
    program::run(
        "qpdf",
        Command::new("qpdf")
            .arg(pdf)
            .arg("--overlay")
            .arg(overlay)
            .arg("--")
            .arg(output),
        None,
    )?;
    Ok(())
}
