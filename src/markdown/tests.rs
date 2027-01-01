// This is free and unencumbered software released into the public domain.

//! Tests that compare what this module does with what Pandoc did, for the
//! Markdown files in `tests/markup/`. Next to each is the markup that
//! Pandoc 3.13 and the Lua filter of engross 0.0.1 gave for it, with the
//! values below, and with the template in `tests/markup/template.typ`,
//! which stands in for `etc/assets/document.typ`.

use super::{Variables, ast, markup_with, read::read};
use crate::Error;
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// The directory of the fixtures.
fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/markup")
}

/// The Markdown files of the fixtures.
fn markdown_files() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(fixtures())
        .expect("the fixtures are there")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "md"))
        .collect();
    files.sort();
    files
}

/// The values that the fixtures are filled in with.
fn values() -> BTreeMap<String, String> {
    [
        ("date of signing", "December 31, 2026"),
        ("purchaser name", r#"Ada "Countess" Lovelace [x] *y*"#),
        ("number of shares", "8,800"),
        ("x", "-1"),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_string(), value.to_string()))
    .collect()
}

/// Returns the markup of a Markdown file, and what the filter found in it,
/// as the fixtures have them.
fn written(path: &Path, template: &str) -> String {
    let variables = Variables {
        author: None,
        font: "Liberation Serif",
        revision: "r1",
    };
    let lines = |lines: &[String]| {
        lines
            .iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>()
    };
    match markup_with(path, &variables, &values(), template) {
        Ok(markup) => format!(
            "{}--- open\n{}--- fields\n{}",
            markup.text,
            lines(&markup.open),
            lines(&markup.fields)
        ),
        Err(Error::Markers { problems, .. }) => format!("--- problems\n{}", lines(&problems)),
        Err(error) => format!("--- error\n{error}\n"),
    }
}

/// Returns where two texts first differ, by their lines.
fn difference(expected: &str, actual: &str) -> String {
    let line = expected
        .lines()
        .zip(actual.lines())
        .position(|(expected, actual)| expected != actual)
        .unwrap_or(expected.lines().count().min(actual.lines().count()));
    let at = |text: &str| text.lines().nth(line).unwrap_or("(the end)").to_string();
    format!(
        "line {}: expected {:?}, written {:?}",
        line + 1,
        at(expected),
        at(actual)
    )
}

#[test]
fn writes_as_pandoc_did() {
    let template = fs::read_to_string(fixtures().join("template.typ")).unwrap();
    let mut failures = Vec::new();
    for path in markdown_files() {
        let expected = fs::read_to_string(path.with_extension("typ")).unwrap();
        let actual = written(&path, &template);
        if actual != expected {
            let name = path.file_name().unwrap().to_string_lossy();
            failures.push(format!("{name}: {}", difference(&expected, &actual)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Runs Pandoc on Markdown text with the given arguments.
fn pandoc(text: &str, args: &[&str]) -> String {
    let mut child = Command::new("pandoc")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("pandoc runs");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    String::from_utf8(output.stdout).unwrap()
}

/// Compares what the reader reads with what Pandoc reads, element for
/// element, as JSON. It's ignored unless asked for, since it needs Pandoc:
/// `cargo test -- --ignored`.
#[test]
#[ignore]
fn reads_as_pandoc_does() {
    let mut failures = Vec::new();
    for path in markdown_files() {
        let text = fs::read_to_string(&path).unwrap();
        let body = super::front_matter(&text).map_or(text.as_str(), |(_, body)| body);
        let json: serde_json::Value =
            serde_json::from_str(&pandoc(&text, &["-f", "gfm+smart", "-t", "json"])).unwrap();
        let expected = serde_json::to_string_pretty(&json["blocks"]).unwrap();
        let actual = serde_json::to_string_pretty(&ast::to_json(&read(body))).unwrap();
        if actual != expected {
            let name = path.file_name().unwrap().to_string_lossy();
            failures.push(format!("{name}: {}", difference(&expected, &actual)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
