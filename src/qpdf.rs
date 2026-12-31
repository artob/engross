// This is free and unencumbered software released into the public domain.

//! Lays PDFs over each other, and takes them apart and joins them, with
//! qpdf: the `qpdf` program, which has to be installed, or, with the
//! `libqpdf` feature, qpdf's library, built in, which runs the same jobs
//! from the same arguments (`library.rs`).

use crate::Error;
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

#[cfg(feature = "libqpdf")]
mod library;

/// Runs qpdf with the arguments `args`, as the `qpdf` program takes them,
/// and returns what it wrote to stdout. Fails if it reports an error or a
/// warning, with what it wrote to stderr.
#[cfg(not(feature = "libqpdf"))]
fn run(args: &[&OsStr]) -> Result<Vec<u8>, Error> {
    let mut command = std::process::Command::new("qpdf");
    command.args(args);
    Ok(crate::program::run("qpdf", &mut command, None)?.stdout)
}

#[cfg(feature = "libqpdf")]
use library::run;

/// Runs qpdf to write a PDF, with a document ID that it derives from the
/// PDF's content, not from the time, so that the same inputs give the same
/// PDF, byte for byte.
fn write(args: &[&OsStr]) -> Result<(), Error> {
    let mut all = vec![OsStr::new("--deterministic-id")];
    all.extend_from_slice(args);
    run(&all)?;
    Ok(())
}

/// Returns how many pages the PDF file `pdf` has.
pub(crate) fn pages(pdf: &Path) -> Result<usize, Error> {
    let stdout = run(&["--show-npages".as_ref(), pdf.as_ref()])?;
    Ok(String::from_utf8_lossy(&stdout)
        .trim()
        .parse()
        .unwrap_or_default())
}

/// Lays the pages of `overlay` over those of `pdf`, page by page, as the
/// PDF file `output`.
pub(crate) fn overlay(pdf: &Path, overlay: &Path, output: &Path) -> Result<(), Error> {
    write(&[
        pdf.as_ref(),
        "--overlay".as_ref(),
        overlay.as_ref(),
        "--".as_ref(),
        output.as_ref(),
    ])
}

/// Writes the pages `pages` of `pdf` (a range of qpdf's, such as `1-11`)
/// as the QDF file `output`: qpdf's plain form of a PDF, with one content
/// stream for each page, to edit as text and repair with
/// [`crate::qdf::fix`].
pub(crate) fn qdf(pdf: &Path, pages: &str, output: &Path) -> Result<(), Error> {
    write(&[
        "--qdf".as_ref(),
        "--object-streams=disable".as_ref(),
        "--coalesce-contents".as_ref(),
        "--warning-exit-0".as_ref(),
        pdf.as_ref(),
        "--pages".as_ref(),
        ".".as_ref(),
        pages.as_ref(),
        "--".as_ref(),
        output.as_ref(),
    ])
}

/// Writes the PDF file `pdf` out again, as the PDF file `output`, as from
/// a QDF file to an ordinary PDF.
pub(crate) fn rewrite(pdf: &Path, output: &Path) -> Result<(), Error> {
    write(&[pdf.as_ref(), output.as_ref()])
}

/// Writes the pages of `pdf` and then those of each of `others`, in order,
/// as the PDF file `output`.
pub(crate) fn join(pdf: &Path, others: &[PathBuf], output: &Path) -> Result<(), Error> {
    let mut args: Vec<&OsStr> = vec![pdf.as_ref(), "--pages".as_ref(), ".".as_ref()];
    args.extend(others.iter().map(|other| other.as_os_str()));
    args.extend::<[&OsStr; 2]>(["--".as_ref(), output.as_ref()]);
    write(&args)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The directory of the fixtures of `qdf.rs`, which qpdf 12.4.2 wrote.
    fn fixtures() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/qdf")
    }

    // These run qpdf, which the `qpdf` program does only where it's
    // installed, so they're ignored unless asked for without `libqpdf`:
    // `cargo test -- --ignored`.

    #[test]
    #[cfg_attr(not(feature = "libqpdf"), ignore)]
    fn counts_pages() {
        assert_eq!(pages(&fixtures().join("white.pdf")).unwrap(), 2);
    }

    #[test]
    #[cfg_attr(not(feature = "libqpdf"), ignore)]
    fn writes_qdf_as_qpdf_did() {
        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("white.qdf");
        qdf(&fixtures().join("white.pdf"), "1-z", &output).unwrap();
        assert_eq!(
            std::fs::read(output).unwrap(),
            std::fs::read(fixtures().join("written.qdf")).unwrap()
        );
    }

    #[test]
    #[cfg_attr(not(feature = "libqpdf"), ignore)]
    fn fails_with_what_qpdf_reports() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing.pdf");
        let Err(Error::Failed { program, log }) = pages(&missing) else {
            panic!("a missing PDF has pages");
        };
        assert_eq!(program, "qpdf");
        assert!(log.starts_with("qpdf: open "), "{log}");
        assert!(log.contains("missing.pdf"), "{log}");
    }
}
