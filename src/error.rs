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

    /// The conversion isn't implemented yet.
    #[error("cannot write `{}`: PDF rendering is not implemented yet", .0.display())]
    Unimplemented(PathBuf),
}
