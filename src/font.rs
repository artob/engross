// This is free and unencumbered software released into the public domain.

//! Chooses the font to set a document in.

use crate::{Error, assets::BUNDLED_FONT, program};
use std::process::Command;

/// The font that a document is set in, unless another is given.
pub const DEFAULT_FONT: &str = "Times New Roman";

/// The font to set a document in, and whether `typst` should look for it
/// among the fonts of the system as well as the bundled ones.
#[derive(Debug)]
pub(crate) struct Font {
    pub(crate) name: String,
    pub(crate) system: bool,
    /// Why the font isn't the one that was asked for.
    pub(crate) warning: Option<String>,
}

/// Chooses the font: the one given, or else the default where the system
/// has it, or else the bundled one, which is as wide, letter for letter.
pub(crate) fn choose(given: Option<&str>) -> Result<Font, Error> {
    let name = given.unwrap_or(DEFAULT_FONT);
    if name == DEFAULT_FONT && !system_fonts()?.iter().any(|font| font == name) {
        return Ok(Font {
            name: BUNDLED_FONT.into(),
            system: false,
            warning: Some(format!("{name} not found: using {BUNDLED_FONT} instead")),
        });
    }
    Ok(Font {
        name: name.into(),
        system: name != BUNDLED_FONT,
        warning: None,
    })
}

/// Returns the names of the fonts that `typst` finds on the system.
pub(crate) fn system_fonts() -> Result<Vec<String>, Error> {
    let output = program::run("typst", Command::new("typst").arg("fonts"), None)?;
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| line.trim().to_string())
        .collect())
}
