// This is free and unencumbered software released into the public domain.

//! Runs the external programs that engross builds on.

use crate::Error;
use std::{
    io::{self, Write},
    process::{Command, Output, Stdio},
    thread,
};
use tracing::debug;

/// Runs a program to completion, with `stdin` as its standard input, and
/// returns its output. Fails if it can't be run, or if it exits with an
/// error, with what it wrote to stderr.
pub(crate) fn run(
    program: &'static str,
    command: &mut Command,
    stdin: Option<&[u8]>,
) -> Result<Output, Error> {
    debug!("Running {command:?}...");
    command
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().map_err(|source| match source.kind() {
        io::ErrorKind::NotFound => Error::NotInstalled(program),
        _ => Error::Run { program, source },
    })?;

    // Write the input from another thread, so that a program that writes
    // much output before it has read all of its input can't block on it:
    let pipe = child.stdin.take();
    let output = thread::scope(|scope| {
        if let (Some(mut pipe), Some(bytes)) = (pipe, stdin) {
            // A program may exit before it reads all of its input, which
            // its exit status then reports:
            scope.spawn(move || pipe.write_all(bytes).ok());
        }
        child.wait_with_output()
    })
    .map_err(|source| Error::Run { program, source })?;

    if !output.status.success() {
        return Err(Error::Failed {
            program,
            log: String::from_utf8_lossy(&output.stderr).trim_end().into(),
        });
    }
    Ok(output)
}
