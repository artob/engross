// This is free and unencumbered software released into the public domain.

//! Signs a PDF for a party who signs offline.

use crate::{Error, assets::Assets, font, qpdf, typst};
use jiff::civil::Date;
use serde_json::Value;
use std::{ffi::OsString, fmt, fs, path::Path};

/// The fonts to set the caption and the date of a signature in, the first
/// of them that the system has, or else the document's font.
const SANS_FONTS: &[&str] = &["Helvetica", "Arial", "Liberation Sans", "Nimbus Sans"];

/// What came of signing a document.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Signing {
    /// The document was signed for the party, on the date.
    Signed { name: String, date: Date },
    /// The document wasn't signed, since it has open placeholders.
    Draft,
    /// The document has no signature block for the party to sign.
    NothingToSign { name: String },
}

impl fmt::Display for Signing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Signed { name, date } => {
                write!(f, "signed for {name} on {}", date.strftime("%B %-d, %Y"))
            },
            Self::Draft => write!(f, "not signed"),
            Self::NothingToSign { name } => write!(f, "nothing to sign for {name}"),
        }
    }
}

/// Signs the PDF file `pdf`, which `typst` compiled from `markup`, for the
/// party `name`: draws the name in handwriting over the rule of each
/// signature block whose "Signature:" is a placeholder and whose "Name:" is
/// the name, and writes the date on the block's "Date:" blank. The
/// signature is a page of its own, which `qpdf` lays over the PDF, which is
/// otherwise as it was.
pub(crate) fn sign(
    markup: &str,
    fonts: &[OsString],
    assets: &Assets,
    pdf: &Path,
    name: &str,
    date: Date,
    document_font: &str,
) -> Result<Signing, Error> {
    let marks = typst::eval(markup, fonts, "query(<sign-here>).map(mark => mark.value)")?;
    let marks: Vec<Value> = marks
        .as_array()
        .into_iter()
        .flatten()
        .filter(|mark| mark["name"] == name)
        .cloned()
        .collect();
    if !marks.iter().any(|mark| mark["kind"] == "signature") {
        return Ok(Signing::NothingToSign { name: name.into() });
    }

    let system_fonts = font::system_fonts()?;
    let sans = SANS_FONTS
        .iter()
        .find(|font| system_fonts.iter().any(|system| system == *font))
        .copied()
        .unwrap_or(document_font);
    let overlay = assets.dir().join("signature.pdf");
    let inputs = [
        ("marks", Value::Array(marks).to_string()),
        ("pages", qpdf::pages(pdf)?.to_string()),
        ("name", name.into()),
        ("sans", sans.into()),
        ("caption", format!("Signed electronically {date}")),
        ("date", date.strftime("%B %-d, %Y").to_string()),
    ];
    typst::compile_file(&assets.signature(), assets, &inputs, &overlay)?;

    let signed = assets.dir().join("signed.pdf");
    qpdf::overlay(pdf, &overlay, &signed)?;
    fs::rename(&signed, pdf).map_err(Error::Temporary)?;
    Ok(Signing::Signed {
        name: name.into(),
        date,
    })
}
