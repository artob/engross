// This is free and unencumbered software released into the public domain.

//! Engross converts Markdown into legal PDFs.
//!
//! [`typeset`] makes a single PDF from a single Markdown file, with Pandoc
//! and Typst, which have to be installed. The `engross` command-line
//! program is a thin wrapper around this library.

mod assets;
mod error;
mod pandoc;
mod program;
mod typst;

pub use error::*;

use assets::{Assets, BUNDLED_FONT};
use std::{fs, path::Path};
use tracing::info;

/// What engross reports about a document that it has typeset.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Report {
    /// The placeholders that are still open, in document order.
    pub open: Vec<String>,
    /// The kinds of the fields to sign with a signing service, in document
    /// order: `signature`, `initials`, `name`, or `date`.
    pub fields: Vec<String>,
    /// What the programs that engross ran warned about, as they wrote it.
    pub warnings: Vec<String>,
}

/// Typesets the Markdown file `input` as the PDF file `output`.
///
/// # Errors
///
/// Returns an error if the output would overwrite the input, if the input
/// can't be read or the output written, or if a program that engross runs
/// is missing or fails.
pub fn typeset(input: &Path, output: &Path) -> Result<Report, Error> {
    if output == input {
        return Err(Error::OutputIsInput(output.into()));
    }
    fs::File::open(input).map_err(|source| Error::Read {
        path: input.into(),
        source,
    })?;
    let assets = Assets::write().map_err(Error::Temporary)?;

    info!("Converting `{}` with Pandoc...", input.display());
    let variables = pandoc::Variables {
        author: None,
        font: BUNDLED_FONT,
        revision: None,
    };
    let markup = pandoc::markup(input, &assets, &variables, "{}")?;
    let mut warnings = markup.warnings;

    info!("Compiling `{}` with Typst...", output.display());
    let fonts = typst::font_options(&assets, false);
    let pdf = assets.dir().join("document.pdf");
    warnings.extend(typst::compile(&markup.text, &fonts, &pdf)?);

    write(&pdf, output)?;
    Ok(Report {
        open: markup.open,
        fields: markup.fields,
        warnings,
    })
}

/// Copies the finished PDF from the temporary directory to `output`, making
/// the directory that it goes in, if need be.
fn write(pdf: &Path, output: &Path) -> Result<(), Error> {
    let error = |source| Error::Write {
        path: output.into(),
        source,
    };
    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(error)?;
    }
    fs::copy(pdf, output).map_err(error)?;
    Ok(())
}
