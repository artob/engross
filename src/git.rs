// This is free and unencumbered software released into the public domain.

//! Finds the Git revision of a draft, for its PDF.

use std::{
    path::Path,
    process::{Command, Stdio},
};

/// Returns the revision of the file `path`: its last commit, as an
/// abbreviated hash and a date ("1a2b3c4 of 2026-12-31"), with ", changed
/// since" if the file has changed since that commit; or "not committed"
/// if Git has no commit of it, as when it isn't in a repository.
pub(crate) fn revision(path: &Path) -> String {
    let directory = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let Some(file) = path.file_name() else {
        return "not committed".into();
    };
    let git = |args: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(directory)
            .args(args)
            .arg("--")
            .arg(file)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let revision = git(&["log", "-1", "--format=%h of %cs"]);
    if revision.is_empty() {
        return "not committed".into();
    }
    if git(&["status", "--porcelain"]).is_empty() {
        revision
    } else {
        format!("{revision}, changed since")
    }
}
