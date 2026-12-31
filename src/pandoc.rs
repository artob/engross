// This is free and unencumbered software released into the public domain.

//! Turns a Markdown file into Typst markup, with Pandoc, the Lua filter,
//! and the template.

use crate::{Error, assets::Assets, program};
use std::{path::Path, process::Command};

/// The Typst markup of a document, and what the filter reported about it.
#[derive(Debug, Default)]
pub(crate) struct Markup {
    /// The markup, for `typst` to compile.
    pub(crate) text: String,
    /// The placeholders that are still open, in document order.
    pub(crate) open: Vec<String>,
    /// The kinds of the fields to sign with a signing service, in document
    /// order.
    pub(crate) fields: Vec<String>,
    /// What else Pandoc wrote to stderr.
    pub(crate) log: Vec<String>,
}

/// The values that the template takes. It puts each inside a Typst string,
/// so [`markup`] escapes them for one.
#[derive(Debug, Default)]
pub(crate) struct Variables<'a> {
    pub(crate) author: Option<&'a str>,
    pub(crate) font: &'a str,
    pub(crate) revision: Option<&'a str>,
}

/// Turns the Markdown file `input` into Typst markup. `values` is a JSON
/// object of the values to fill in the placeholders with.
pub(crate) fn markup(
    input: &Path,
    assets: &Assets,
    variables: &Variables,
    values: &str,
) -> Result<Markup, Error> {
    let mut command = Command::new("pandoc");
    command
        .arg(input)
        .args([
            "--from=gfm+smart+yaml_metadata_block",
            "--to=typst",
            "--wrap=preserve",
        ])
        .arg(prefixed("--lua-filter=", &assets.filter()))
        .arg(prefixed("--template=", &assets.template()))
        .env("ENGROSS_FILTER_VALUES", values);
    if let Some(author) = variables.author {
        command.arg("-V").arg(format!("author={}", escaped(author)));
    }
    command
        .arg("-V")
        .arg(format!("font={}", escaped(variables.font)));
    if let Some(revision) = variables.revision {
        command
            .arg("-V")
            .arg(format!("revision={}", escaped(revision)));
    }
    let output = program::run("pandoc", &mut command, None)?;

    // Pandoc writes UTF-8, whatever the locale is:
    let mut markup = Markup {
        text: String::from_utf8_lossy(&output.stdout).into(),
        ..Default::default()
    };
    for line in String::from_utf8_lossy(&output.stderr).lines() {
        if let Some(text) = line.strip_prefix("open: ") {
            markup.open.push(text.into());
        } else if let Some(kind) = line.strip_prefix("field: ") {
            markup.fields.push(kind.into());
        } else if !line.trim().is_empty() {
            markup.log.push(line.into());
        }
    }
    Ok(markup)
}

/// Returns text escaped to go inside a Typst string, as Pandoc puts a
/// variable into the template as it's given.
fn escaped(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Returns an option and a path as one argument, as in `--template=path`.
fn prefixed(option: &str, path: &Path) -> std::ffi::OsString {
    let mut argument = std::ffi::OsString::from(option);
    argument.push(path);
    argument
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_text_for_a_typst_string() {
        assert_eq!(escaped("Times New Roman"), "Times New Roman");
        assert_eq!(
            escaped(r#"Ada "Countess" Lovelace"#),
            r#"Ada \"Countess\" Lovelace"#
        );
        assert_eq!(escaped(r"C:\Fonts"), r"C:\\Fonts");
    }
}
