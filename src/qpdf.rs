// This is free and unencumbered software released into the public domain.

//! Lays PDFs over each other, and takes them apart and joins them, with
//! qpdf.

use crate::{Error, program};
use std::{path::Path, process::Command};

/// Returns a `qpdf` command that writes a PDF with a document ID that it
/// derives from the PDF's content, not from the time, so that the same
/// inputs give the same PDF, byte for byte.
fn writer() -> Command {
    let mut command = Command::new("qpdf");
    command.arg("--deterministic-id");
    command
}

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
        writer()
            .arg(pdf)
            .arg("--overlay")
            .arg(overlay)
            .arg("--")
            .arg(output),
        None,
    )?;
    Ok(())
}

/// Writes the pages `pages` of `pdf` (a range of qpdf's, such as `1-11`)
/// as the QDF file `output`: qpdf's plain form of a PDF, with one content
/// stream for each page, to edit as text and repair with [`fix_qdf`].
pub(crate) fn qdf(pdf: &Path, pages: &str, output: &Path) -> Result<(), Error> {
    program::run(
        "qpdf",
        writer()
            .args([
                "--qdf",
                "--object-streams=disable",
                "--coalesce-contents",
                "--warning-exit-0",
            ])
            .arg(pdf)
            .args(["--pages", ".", pages, "--"])
            .arg(output),
        None,
    )?;
    Ok(())
}

/// Returns the QDF file `qdf` repaired, after edits that changed the
/// lengths of its streams.
pub(crate) fn fix_qdf(qdf: &Path) -> Result<Vec<u8>, Error> {
    Ok(program::run("fix-qdf", Command::new("fix-qdf").arg(qdf), None)?.stdout)
}

/// Writes the PDF file `pdf` out again, as the PDF file `output`, as from
/// a QDF file to an ordinary PDF.
pub(crate) fn rewrite(pdf: &Path, output: &Path) -> Result<(), Error> {
    program::run("qpdf", writer().arg(pdf).arg(output), None)?;
    Ok(())
}

/// Writes the pages of `pdf` and then those of each of `others`, in order,
/// as the PDF file `output`.
pub(crate) fn join(pdf: &Path, others: &[std::path::PathBuf], output: &Path) -> Result<(), Error> {
    program::run(
        "qpdf",
        writer()
            .arg(pdf)
            .args(["--pages", "."])
            .args(others)
            .arg("--")
            .arg(output),
        None,
    )?;
    Ok(())
}
