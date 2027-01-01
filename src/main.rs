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

    /// A YAML file of values to fill in placeholders with, such as
    /// `date of signing: December 31, 2026`.
    #[clap(long, value_name = "FILE", env = "ENGROSS_FILL")]
    fill: Option<Utf8PathBuf>,

    /// A value to fill in a placeholder with, over any that --fill gives,
    /// such as `--set "date of signing=December 31, 2026"`.
    #[clap(long, value_name = "NAME=VALUE", value_parser = setting)]
    set: Vec<(String, String)>,

    /// Sign the document for this party, as the "Name:" of its signature
    /// block gives it.
    #[clap(long, value_name = "NAME", conflicts_with = "check")]
    sign: Option<String>,

    /// The date of signing [default: today, in the local time zone].
    #[clap(long, value_name = "YYYY-MM-DD", env = "ENGROSS_DATE", value_parser = date)]
    date: Option<engross::Date>,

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

    #[error("`{input}` has {count} open {}, so it isn't signed", if *.count == 1 { "placeholder" } else { "placeholders" })]
    NotSigned { input: Utf8PathBuf, count: usize },

    #[error("`{input}` has no signature block for {name} to sign")]
    NothingToSign { input: Utf8PathBuf, name: String },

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
                Values { .. } => EX_DATAERR,
                FrontMatter { .. } => EX_DATAERR,
                Markers { .. } => EX_DATAERR,
                AttachmentNotFound { .. } => EX_NOINPUT,
                Write { .. } => EX_CANTCREAT,
                Temporary(_) => EX_IOERR,
                NotInstalled(_) => EX_UNAVAILABLE,
                Run { .. } => EX_OSERR,
                Failed { .. } => EX_DATAERR,
                _ => EX_SOFTWARE,
            },
            ProgramError::Open { .. } => EX_DATAERR,
            ProgramError::NotSigned { .. } => EX_DATAERR,
            ProgramError::NothingToSign { .. } => EX_DATAERR,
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
/// Returns errors for conflicting paths, an unreadable input, a failed
/// conversion, open placeholders with `--check`, or `--sign` signing
/// nothing.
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
    if let Some(fill) = options.fill.filter(|path| !path.as_str().trim().is_empty()) {
        engross.values = engross::Values::from_yaml_file(fill.as_std_path())?;
    }
    for (name, value) in &options.set {
        engross.values.insert(name, value.as_str());
    }
    engross.signer = given(options.sign);
    engross.date = options.date;

    // List the open placeholders, if requested:
    if options.check {
        let report = engross::check(input.as_std_path(), &engross)?;
        let program = env!("CARGO_PKG_NAME");
        for warning in &report.warnings {
            eprintln!("{program}: warning: {warning}");
        }
        let open = report.open;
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

    // Fail if `--sign` signed nothing, having written the PDF all the same,
    // so that a script doesn't take an unsigned PDF for a signed one:
    match report.signing {
        Some(engross::Signing::Draft) => Err(ProgramError::NotSigned {
            input,
            count: report.open.len(),
        }),
        Some(engross::Signing::NothingToSign { name }) => {
            Err(ProgramError::NothingToSign { input, name })
        },
        _ => Ok(()),
    }
}

/// Parses a `NAME=VALUE` setting of `--set`.
fn setting(text: &str) -> Result<(String, String), String> {
    match text.split_once('=') {
        Some((name, value)) if !name.trim().is_empty() => Ok((name.into(), value.into())),
        _ => Err("expected NAME=VALUE, such as \"date of signing=December 31, 2026\"".into()),
    }
}

/// Parses a `YYYY-MM-DD` date of `--date`.
fn date(text: &str) -> Result<engross::Date, String> {
    let error = || "expected a date as YYYY-MM-DD, such as 2026-12-31".to_string();
    if text.len() != 10 {
        return Err(error());
    }
    text.parse().map_err(|_| error())
}

/// Returns an option's value, unless it's blank.
fn given(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty())
}
