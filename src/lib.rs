// This is free and unencumbered software released into the public domain.

//! Engross converts Markdown into legal PDFs.
//!
//! [`typeset`] makes a single PDF from a single Markdown file, with Typst,
//! which is built in, and qpdf, which has to be installed to sign the PDF
//! or attach others to it, unless engross is built with the `libqpdf`
//! feature, which builds in qpdf's library. The `engross` command-line
//! program is a thin wrapper around this library.

mod assets;
mod attach;
mod error;
mod font;
mod git;
mod markdown;
#[cfg(not(feature = "libqpdf"))]
mod program;
mod qdf;
mod qpdf;
mod sign;
mod typst;
mod values;

pub use error::*;
pub use font::DEFAULT_FONT;
pub use jiff::civil::Date;
pub use sign::Signing;
pub use values::Values;

use assets::{Assets, BUNDLED_FONT};
use std::{fmt, fs, path::Path};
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
    /// The values to fill in placeholders with.
    pub values: Values,
    /// The party to sign the document for, offline: each signature block
    /// whose "Signature:" is a placeholder and whose "Name:" is this name.
    /// Nothing is signed while a placeholder is open.
    pub signer: Option<String>,
    /// The date of signing. If it's none, it's today's, in the local time
    /// zone (as `TZ` or the system gives it).
    pub date: Option<Date>,
}

/// What engross reports about a document that it has typeset, or checked.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Report {
    /// The placeholders that are still open, in document order.
    pub open: Vec<String>,
    /// The kinds of the fields to sign with a signing service, in document
    /// order: `signature`, `initials`, `name`, or `date`.
    pub fields: Vec<String>,
    /// What came of signing the document, if a signer was given.
    pub signing: Option<Signing>,
    /// How many pages of other PDFs were attached, if the front matter of
    /// the document attaches any.
    pub attached: Option<usize>,
    /// What engross warns about, such as a font that it couldn't find, or
    /// a value that isn't filled in as it's written.
    pub warnings: Vec<String>,
    /// What the programs that engross ran wrote to stderr, as they wrote
    /// it, such as their warnings.
    pub log: Vec<String>,
}

impl fmt::Display for Report {
    /// Writes the state of the document in a few words, such as "draft, 3
    /// open, 2 to sign".
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.open.len() {
            0 => write!(f, "nothing open")?,
            count => write!(f, "draft, {count} open")?,
        }
        if !self.fields.is_empty() {
            write!(f, ", {} to sign", self.fields.len())?;
        }
        if let Some(signing) = &self.signing {
            write!(f, ", {signing}")?;
        }
        match self.attached {
            None => {},
            Some(1) => write!(f, ", 1 page attached")?,
            Some(count) => write!(f, ", {count} pages attached")?,
        }
        Ok(())
    }
}

/// Typesets the Markdown file `input` as the PDF file `output`, signs it
/// if a signer is given, and attaches the PDFs that its front matter names
/// after its own pages, the last of all.
///
/// # Errors
///
/// Returns an error if the output would overwrite the input, if the input
/// can't be read or the output written, if its front matter isn't YAML or
/// its field markers aren't right, if a program that engross runs is
/// missing or fails, or if Typst fails.
pub fn typeset(input: &Path, output: &Path, options: &Options) -> Result<Report, Error> {
    if output == input {
        return Err(Error::OutputIsInput(output.into()));
    }
    readable(input)?;
    let attachments = attach::attachments(input)?;
    let assets = Assets::write().map_err(Error::Temporary)?;
    let font = font::choose(options.font.as_deref());

    info!("Converting `{}` into Typst markup...", input.display());
    let revision = git::revision(input);
    let variables = markdown::Variables {
        author: options.author.as_deref(),
        font: &font.name,
        revision: &revision,
    };
    let markup = markdown::markup(input, &variables, &options.values.to_map())?;
    let mut log = Vec::new();

    info!("Compiling `{}` with Typst...", output.display());
    let fonts = typst::fonts(&assets, font.system);
    let pdf = assets.dir().join("document.pdf");
    let (document, warnings) = typst::compile(&markup.text, &fonts, &pdf)?;
    log.extend(warnings);

    let signing = match &options.signer {
        None => None,
        Some(_) if !markup.open.is_empty() => Some(Signing::Draft),
        Some(name) => {
            info!("Signing `{}` for {name}...", output.display());
            let date = options.date.unwrap_or_else(today);
            Some(sign::sign(
                &document, &assets, &pdf, name, date, &font.name,
            )?)
        },
    };

    let attached = if attachments.is_empty() {
        None
    } else {
        info!(
            "Attaching {} PDFs to `{}`...",
            attachments.len(),
            output.display()
        );
        Some(attach::attach(&pdf, &attachments, &assets)?)
    };

    write(&pdf, output)?;
    Ok(Report {
        open: markup.open,
        fields: markup.fields,
        signing,
        attached,
        warnings: font.warning.into_iter().collect(),
        log,
    })
}

/// Checks the Markdown file `input` without typesetting it, and reports
/// the placeholders that are still open and the fields to sign, in
/// document order, with a warning for each value that's filled in
/// otherwise than as it's written, such as `yes` as `true`.
///
/// # Errors
///
/// Returns an error if the input can't be read, or if its front matter
/// isn't YAML or its field markers aren't right, such as one that isn't
/// known.
pub fn check(input: &Path, options: &Options) -> Result<Report, Error> {
    readable(input)?;
    let variables = markdown::Variables {
        font: BUNDLED_FONT,
        ..Default::default()
    };
    // A marker stands in for each value that the filter fills in otherwise
    // than as it's written, to find whether it's filled in at all. Any
    // value fills in the same placeholders, so the same ones are left open.
    let (values, markers) = options.values.to_marked_map();
    let markup = markdown::markup(input, &variables, &values)?;
    let warnings = markers
        .into_iter()
        .filter(|(marker, _)| markup.text.contains(marker.as_str()))
        .map(|(_, warning)| warning)
        .collect();
    Ok(Report {
        open: markup.open,
        fields: markup.fields,
        warnings,
        ..Default::default()
    })
}

/// Returns today's date, in the local time zone.
fn today() -> Date {
    jiff::ZonedDateTime::now().date()
}

/// Fails unless the input file can be read.
fn readable(input: &Path) -> Result<(), Error> {
    fs::File::open(input).map_err(|source| Error::Read {
        path: input.into(),
        source,
    })?;
    Ok(())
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
