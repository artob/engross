// This is free and unencumbered software released into the public domain.

use clientele::{
    StandardOptions,
    SysexitsError::{self, *},
    crates::camino::Utf8PathBuf,
    crates::clap::{self, CommandFactory, FromArgMatches, Parser},
};
use std::io::{self, Write};
use thiserror::Error;

/// Engross converts Markdown into legal PDFs.
#[derive(Debug, Parser)]
#[command(name = "Engross", long_about)]
#[command(arg_required_else_help = true)]
struct Options {
    #[clap(flatten)]
    flags: StandardOptions,

    /// The Markdown file to convert.
    #[clap(required_unless_present_any = ["license", "version"])]
    input: Option<Utf8PathBuf>,

    /// The PDF file to write [default: the input file with a .pdf extension].
    #[clap(short, long)]
    output: Option<Utf8PathBuf>,

    /// List the open placeholders without writing a PDF, and fail if any is
    /// open.
    #[clap(long, conflicts_with = "output")]
    check: bool,

    /// The author of the document, for the PDF's metadata [default: none].
    #[clap(long, value_name = "NAME", env = "ENGROSS_AUTHOR")]
    author: Option<String>,

    /// The font to set the document in [default: Times New Roman, or else
    /// the bundled Liberation Serif].
    #[clap(long, value_name = "NAME", env = "ENGROSS_FONT")]
    font: Option<String>,
}

#[derive(Debug, Error)]
pub enum ProgramError {
    #[error(transparent)]
    Engross(#[from] engross::Error),

    #[error("`{input}` has {count} open {}", if *.count == 1 { "placeholder" } else { "placeholders" })]
    Open { input: Utf8PathBuf, count: usize },

    #[error(transparent)]
    Io(#[from] io::Error),
}

impl From<&ProgramError> for SysexitsError {
    fn from(error: &ProgramError) -> Self {
        use engross::Error::*;
        match error {
            ProgramError::Engross(error) => match error {
                OutputIsInput(_) => EX_USAGE,
                Read { source, .. } => source.into(),
                Write { .. } => EX_CANTCREAT,
                Temporary(_) => EX_IOERR,
                NotInstalled(_) => EX_UNAVAILABLE,
                Run { .. } => EX_OSERR,
                Failed { .. } => EX_DATAERR,
                _ => EX_SOFTWARE,
            },
            ProgramError::Open { .. } => EX_DATAERR,
            ProgramError::Io(error) => error.into(),
        }
    }
}

/// CLI entry point returning a sysexits-style process status.
pub fn main() -> SysexitsError {
    match run() {
        Ok(()) => EX_OK,
        Err(error) => {
            // Write directly to stderr, since the error may predate logging
            // setup; a failure to report it must not mask its exit status:
            let program = env!("CARGO_PKG_NAME");
            let _ = writeln!(io::stderr(), "{program}: error: {error}");
            (&error).into()
        },
    }
}

/// Parses arguments, resolves the input and output paths, and converts.
///
/// # Errors
///
/// Returns errors for conflicting paths, an unreadable input, or a failed
/// conversion.
pub fn run() -> Result<(), ProgramError> {
    // Load environment variables from `.env`:
    clientele::dotenv().ok();

    // Expand wildcards and @argfiles:
    let args = clientele::args_os()?;

    // Parse command-line options, honoring `--color` in help and errors:
    let mut command = Options::command().color(clientele::color_choice(&args));
    let options = command
        .try_get_matches_from_mut(args)
        .and_then(|matches| Options::from_arg_matches(&matches))
        .unwrap_or_else(|error| error.format(&mut command).exit());

    // Print the program version, if requested:
    if options.flags.version {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    // Print the program license, if requested:
    if options.flags.license {
        print!("{}", include_str!("../UNLICENSE"));
        return Ok(());
    }

    // Configure diagnostic output to stderr, per `-v`, `-d`, and `--color`:
    clientele::tracing::init_tracing_subscriber(&options.flags);

    // Clap requires the input unless `--license` or `--version` was given:
    let input = options.input.expect("input is required");

    let mut engross = engross::Options::default();
    engross.author = given(options.author);
    engross.font = given(options.font);

    // List the open placeholders, if requested:
    if options.check {
        let open = engross::check(input.as_std_path(), &engross)?;
        if open.is_empty() {
            println!("{input}: nothing open");
            return Ok(());
        }
        println!("{input}: {} open", open.len());
        for text in &open {
            println!("  [{text}]");
        }
        let count = open.len();
        return Err(ProgramError::Open { input, count });
    }

    let output = options
        .output
        .unwrap_or_else(|| input.with_extension("pdf"));
    let report = engross::typeset(input.as_std_path(), output.as_std_path(), &engross)?;
    let program = env!("CARGO_PKG_NAME");
    for warning in &report.warnings {
        eprintln!("{program}: warning: {warning}");
    }
    for line in &report.log {
        eprintln!("{line}");
    }
    eprintln!("{output}: {report}");
    Ok(())
}

/// Returns an option's value, unless it's blank.
fn given(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty())
}
