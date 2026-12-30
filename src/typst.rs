// This is free and unencumbered software released into the public domain.

//! Compiles Typst markup into a PDF, and queries it, with Typst.

use crate::{Error, assets::Assets, program};
use std::{ffi::OsString, path::Path, process::Command};

/// The options that tell `typst` where to look for fonts: among the bundled
/// ones, and also among those of the system, unless the font is the bundled
/// one.
pub(crate) fn font_options(assets: &Assets, system_fonts: bool) -> Vec<OsString> {
    let mut options = vec!["--font-path".into(), assets.fonts().into()];
    if !system_fonts {
        options.push("--ignore-system-fonts".into());
    }
    options
}

/// Compiles `markup` into the PDF file `output`. Returns what `typst` wrote
/// to stderr, such as a warning that it can't find a font.
pub(crate) fn compile(
    markup: &str,
    fonts: &[OsString],
    output: &Path,
) -> Result<Option<String>, Error> {
    let mut command = Command::new("typst");
    command.arg("compile").args(fonts).arg("-").arg(output);
    let result = program::run("typst", &mut command, Some(markup.as_bytes()))?;
    let log = String::from_utf8_lossy(&result.stderr)
        .trim_end()
        .to_string();
    Ok((!log.is_empty()).then_some(log))
}

/// Evaluates `expression` in the context of the document that `markup`
/// makes, and returns its value.
pub(crate) fn eval(
    markup: &str,
    fonts: &[OsString],
    expression: &str,
) -> Result<serde_json::Value, Error> {
    let mut command = Command::new("typst");
    command
        .arg("eval")
        .args(fonts)
        .args(["--in", "-", expression]);
    let result = program::run("typst", &mut command, Some(markup.as_bytes()))?;
    serde_json::from_slice(&result.stdout).map_err(|error| Error::Failed {
        program: "typst",
        log: format!("cannot read what `typst eval` returned: {error}"),
    })
}

/// Compiles the Typst file `file`, with the given inputs, into the PDF
/// file `output`, with the bundled fonts as well as those of the system.
pub(crate) fn compile_file(
    file: &Path,
    assets: &Assets,
    inputs: &[(&str, String)],
    output: &Path,
) -> Result<(), Error> {
    let mut command = Command::new("typst");
    command
        .arg("compile")
        .arg("--font-path")
        .arg(assets.fonts());
    for (key, value) in inputs {
        command.arg("--input").arg(format!("{key}={value}"));
    }
    command.arg(file).arg(output);
    program::run("typst", &mut command, None)?;
    Ok(())
}
