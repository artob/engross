// This is free and unencumbered software released into the public domain.

//! Tests of the exit statuses of the `engross` program, when `--sign` signs
//! nothing. Neither case runs qpdf, so they need none installed.

#![cfg(feature = "cli")]

use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

/// A draft with a placeholder open, and a signature block for Ada Lovelace.
const DRAFT: &str = "\
# Agreement

This Agreement is made as of [effective date].

Signature: [signature]\\
Name: Ada Lovelace\\
Date: [date]
";

/// The exit status of `EX_DATAERR`.
const EX_DATAERR: i32 = 65;

/// Runs `engross` with the arguments on a copy of the draft, in a directory
/// of its own, and returns what it did, and the path of the PDF.
fn engross(name: &str, draft: &str, args: &[&str]) -> (Output, PathBuf) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("draft.md"), draft).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_engross"))
        .args(args)
        .arg("draft.md")
        .current_dir(&dir)
        .env_remove("ENGROSS_FILL")
        .env_remove("ENGROSS_DATE")
        .env_remove("ENGROSS_AUTHOR")
        .env_remove("ENGROSS_FONT")
        .output()
        .unwrap();
    (output, dir.join("draft.pdf"))
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn draft_without_sign_succeeds() {
    let (output, pdf) = engross("draft-without-sign", DRAFT, &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(pdf.exists());
}

#[test]
fn sign_fails_for_a_draft() {
    let (output, pdf) = engross("sign-draft", DRAFT, &["--sign", "Ada Lovelace"]);
    let stderr = stderr(&output);
    assert_eq!(output.status.code(), Some(EX_DATAERR), "{stderr}");
    assert!(
        stderr.contains("draft.pdf: draft, 1 open, not signed\n"),
        "{stderr}"
    );
    assert!(
        stderr.contains("engross: error: `draft.md` has 1 open placeholder, so it isn't signed\n"),
        "{stderr}"
    );
    assert!(pdf.exists(), "the PDF is written all the same");
}

#[test]
fn sign_fails_without_a_block_to_sign() {
    let draft = DRAFT.replace("[effective date]", "December 10, 2026");
    let (output, pdf) = engross("sign-nobody", &draft, &["--sign", "Nobody"]);
    let stderr = stderr(&output);
    assert_eq!(output.status.code(), Some(EX_DATAERR), "{stderr}");
    assert!(
        stderr.contains("draft.pdf: nothing open, nothing to sign for Nobody\n"),
        "{stderr}"
    );
    assert!(
        stderr.contains("engross: error: `draft.md` has no signature block for Nobody to sign\n"),
        "{stderr}"
    );
    assert!(pdf.exists(), "the PDF is written all the same");
}
