// This is free and unencumbered software released into the public domain.

use std::{io, path::PathBuf};
use thiserror::Error;

/// An error that keeps engross from writing a PDF.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// The output file is the input file.
    #[error("the output file would overwrite the input file: `{}`", .0.display())]
    OutputIsInput(PathBuf),

    /// The input file can't be read.
    #[error("cannot read `{}`: {source}", path.display())]
    Read { path: PathBuf, source: io::Error },

    /// The file of placeholder values isn't a mapping of placeholders to
    /// values.
    #[error("cannot read the placeholder values in `{}`: {message}", path.display())]
    Values { path: PathBuf, message: String },

    /// The front matter of the input file isn't YAML.
    #[error("cannot read the front matter of `{}`: {message}", path.display())]
    FrontMatter { path: PathBuf, message: String },

    /// The input file has field markers that a signing service would
    /// reject, such as an unknown one, and these are the problems.
    #[error(
        "`{}` has field markers that a signing service would reject:\n{}",
        path.display(),
        problems.join("\n")
    )]
    Markers {
        path: PathBuf,
        problems: Vec<String>,
    },

    /// A PDF that the front matter of the input file attaches isn't there.
    #[error("`{}` attaches `{file}`, which isn't found", path.display())]
    AttachmentNotFound { path: PathBuf, file: String },

    /// The output file can't be written.
    #[error("cannot write `{}`: {source}", path.display())]
    Write { path: PathBuf, source: io::Error },

    /// The temporary files can't be written.
    #[error("cannot write the temporary files: {0}")]
    Temporary(io::Error),

    /// The pages of an attachment, which qpdf wrote out plainly and from
    /// which engross removed the white text, can't be put back together.
    #[error("cannot repair the pages of `{}` after removing their white text: {message}", path.display())]
    Repair { path: PathBuf, message: String },

    /// A program that engross runs isn't installed.
    #[error("cannot find `{0}`, which engross needs installed")]
    NotInstalled(&'static str),

    /// A program that engross runs can't be run.
    #[error("cannot run `{program}`: {source}")]
    Run {
        program: &'static str,
        source: io::Error,
    },

    /// A program that engross runs failed, and wrote this to stderr; or
    /// Typst failed, and reported this, as the `typst` program would.
    #[error("`{program}` failed:\n{log}")]
    Failed { program: &'static str, log: String },
}
