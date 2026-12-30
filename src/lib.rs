// This is free and unencumbered software released into the public domain.

//! Engross converts Markdown into legal PDFs.
//!
//! [`typeset`] makes a single PDF from a single Markdown file, with Pandoc
//! and Typst, which have to be installed. The `engross` command-line
//! program is a thin wrapper around this library.

mod assets;
mod error;
mod font;
mod git;
mod pandoc;
mod program;
mod typst;

pub use error::*;
pub use font::DEFAULT_FONT;

use assets::Assets;
use std::{fs, path::Path};
use tracing::info;

/// How to typeset a document.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Options {
    /// The author of the document, for the PDF's metadata. A PDF names no
    /// author unless one is given.
    pub author: Option<String>,
    /// The font to set the document in. If it's none, the document is set
    /// in [`DEFAULT_FONT`] where the system has it, or else in the bundled
    /// Liberation Serif, which is as wide, letter for letter.
    pub font: Option<String>,
}

/// What engross reports about a document that it has typeset.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Report {
    /// The placeholders that are still open, in document order.
    pub open: Vec<String>,
    /// The kinds of the fields to sign with a signing service, in document
    /// order: `signature`, `initials`, `name`, or `date`.
    pub fields: Vec<String>,
    /// What engross warns about, such as a font that it couldn't find.
    pub warnings: Vec<String>,
    /// What the programs that engross ran wrote to stderr, as they wrote
    /// it, such as their warnings.
    pub log: Vec<String>,
}

/// Typesets the Markdown file `input` as the PDF file `output`.
///
/// # Errors
///
/// Returns an error if the output would overwrite the input, if the input
/// can't be read or the output written, or if a program that engross runs
/// is missing or fails.
pub fn typeset(input: &Path, output: &Path, options: &Options) -> Result<Report, Error> {
    if output == input {
        return Err(Error::OutputIsInput(output.into()));
    }
    fs::File::open(input).map_err(|source| Error::Read {
        path: input.into(),
        source,
    })?;
    let assets = Assets::write().map_err(Error::Temporary)?;
    let font = font::choose(options.font.as_deref())?;

    info!("Converting `{}` with Pandoc...", input.display());
    let revision = git::revision(input);
    let variables = pandoc::Variables {
        author: options.author.as_deref(),
        font: &font.name,
        revision: Some(&revision),
    };
    let markup = pandoc::markup(input, &assets, &variables, "{}")?;
    let mut log = markup.log;

    info!("Compiling `{}` with Typst...", output.display());
    let fonts = typst::font_options(&assets, font.system);
    let pdf = assets.dir().join("document.pdf");
    log.extend(typst::compile(&markup.text, &fonts, &pdf)?);

    write(&pdf, output)?;
    Ok(Report {
        open: markup.open,
        fields: markup.fields,
        warnings: font.warning.into_iter().collect(),
        log,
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
