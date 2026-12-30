// This is free and unencumbered software released into the public domain.

//! Engross converts Markdown into legal PDFs.
//!
//! [`typeset`] makes a single PDF from a single Markdown file. The `engross`
//! command-line program is a thin wrapper around this library.

mod error;
pub use error::*;

use std::path::Path;
use tracing::info;

/// Typesets the Markdown file `input` as the PDF file `output`.
///
/// # Errors
///
/// Returns an error if the output would overwrite the input, if the input
/// can't be read, or if the conversion fails.
pub fn typeset(input: &Path, output: &Path) -> Result<(), Error> {
    if output == input {
        return Err(Error::OutputIsInput(output.into()));
    }

    info!("Reading `{}`...", input.display());
    let _markdown = std::fs::read_to_string(input).map_err(|source| Error::Read {
        path: input.into(),
        source,
    })?;

    // TODO: render the Markdown input into the PDF output.
    Err(Error::Unimplemented(output.into()))
}
