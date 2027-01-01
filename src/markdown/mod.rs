// This is free and unencumbered software released into the public domain.

//! Turns a Markdown file into Typst markup, as Pandoc did with the Lua
//! filter and the template that engross gave it: comrak reads the
//! Markdown, a port of the filter turns it into calls to the functions of
//! the template, and a port of Pandoc's Typst writer writes them out.

mod ast;
mod doc;
mod filter;
mod read;
mod write;

#[cfg(test)]
mod tests;

use crate::Error;
use ast::{Block, Inline, Meta};
use doc::{Doc, literal, render};
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::Path};
use write::Wrap;

/// The template, with the Typst functions that the filter calls.
const TEMPLATE: &str = include_str!("../../etc/assets/document.typ");

/// The Typst markup of a document, and what the filter found in it.
#[derive(Debug, Default)]
pub(crate) struct Markup {
    /// The markup, for Typst to compile.
    pub(crate) text: String,
    /// The placeholders that are still open, in document order.
    pub(crate) open: Vec<String>,
    /// The kinds of the fields to sign with a signing service, in document
    /// order.
    pub(crate) fields: Vec<String>,
}

/// The values that the template takes, besides the document's own. It
/// puts each inside a Typst string, so [`markup`] escapes them for one.
#[derive(Debug, Default)]
pub(crate) struct Variables<'a> {
    pub(crate) author: Option<&'a str>,
    pub(crate) font: &'a str,
    pub(crate) revision: &'a str,
}

/// Turns the Markdown file `input` into Typst markup. `values` are the
/// values to fill in the placeholders with, by name.
pub(crate) fn markup(
    input: &Path,
    variables: &Variables,
    values: &BTreeMap<String, String>,
) -> Result<Markup, Error> {
    markup_with(input, variables, values, TEMPLATE)
}

/// Turns the Markdown file `input` into Typst markup, as [`markup`] does,
/// with another template.
fn markup_with(
    input: &Path,
    variables: &Variables,
    values: &BTreeMap<String, String>,
    template: &str,
) -> Result<Markup, Error> {
    let text = fs::read_to_string(input).map_err(|source| Error::Read {
        path: input.into(),
        source,
    })?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let (mut meta, body) = match front_matter(text) {
        None => (BTreeMap::new(), text),
        Some((yaml, body)) => {
            let meta = meta_of(yaml).map_err(|message| Error::FrontMatter {
                path: input.into(),
                message,
            })?;
            (meta, body)
        },
    };
    let filtered =
        filter::filter(read::read(body), &mut meta, values).map_err(|problems| Error::Markers {
            path: input.into(),
            problems,
        })?;
    Ok(Markup {
        text: fill(template, &filtered, &meta, variables),
        open: filtered.open,
        fields: filtered.fields,
    })
}

/// Reads the front matter as Pandoc does: each text as Markdown.
fn meta_of(yaml: &str) -> Result<BTreeMap<String, Meta>, String> {
    let value: Value = serde_saphyr::from_str(yaml).map_err(|error| error.to_string())?;
    let Value::Object(map) = value else {
        return Ok(BTreeMap::new());
    };
    Ok(map
        .into_iter()
        .map(|(key, value)| (key, meta_value(value)))
        .collect())
}

fn meta_value(value: Value) -> Meta {
    match value {
        Value::Null => Meta::String(String::new()),
        Value::Bool(value) => Meta::Bool(value),
        Value::Number(number) => Meta::String(number.to_string()),
        // Text that ends in a line break, as a block of YAML does, is
        // blocks, and otherwise a paragraph is inlines:
        Value::String(text) => {
            let blocks = read::read(&text);
            match blocks.as_slice() {
                [Block::Para(inlines) | Block::Plain(inlines)]
                    if !text.trim_end_matches([' ', '\t']).ends_with('\n') =>
                {
                    Meta::Inlines(inlines.clone())
                },
                _ => Meta::Blocks(blocks),
            }
        },
        Value::Array(values) => Meta::List(values.into_iter().map(meta_value).collect()),
        Value::Object(map) => Meta::Map(
            map.into_iter()
                .map(|(key, value)| (key, meta_value(value)))
                .collect(),
        ),
    }
}

/// Fills in the template, as Pandoc's templates fill in their variables:
/// each value is a piece of the layout of the whole.
fn fill(
    template: &str,
    filtered: &filter::Filtered,
    meta: &BTreeMap<String, Meta>,
    variables: &Variables,
) -> String {
    let mut doc = Doc::Empty;
    let mut rest = template;
    while let Some(start) = rest.find('$') {
        doc = doc + literal(&rest[..start]);
        let after = &rest[start + 1..];
        let end = after.find('$').expect("the template closes its variables");
        doc = doc
            + match &after[..end] {
                "" => literal("$"),
                "style" => text(&filtered.style),
                "title" => text(&filtered.title),
                "author" => match variables.author {
                    Some(author) => literal(&escaped(author)),
                    None => meta.get("author").map_or(Doc::Empty, value),
                },
                "font" => literal(&escaped(variables.font)),
                "revision" => literal(&escaped(variables.revision)),
                "body" => write::blocks(&filtered.blocks, Wrap::Preserve),
                _ => Doc::Empty,
            };
        rest = &after[end + 1..];
    }
    render(doc + literal(rest))
}

/// Writes plain text as markup, as Pandoc writes text that isn't Markdown
/// into a template, such as the title that the filter gives it.
fn text(text: &str) -> Doc {
    let mut inlines = Vec::new();
    let mut word = String::new();
    let mut space = String::new();
    for c in text.chars() {
        if matches!(c, ' ' | '\t' | '\r' | '\n') {
            if !word.is_empty() {
                inlines.push(Inline::Str(std::mem::take(&mut word)));
            }
            space.push(c);
        } else {
            if !space.is_empty() {
                inlines.push(space_of(&std::mem::take(&mut space)));
            }
            word.push(c);
        }
    }
    if !word.is_empty() {
        inlines.push(Inline::Str(word));
    }
    if !space.is_empty() {
        inlines.push(space_of(&space));
    }
    write::inlines(&inlines, Wrap::Preserve).chomp()
}

fn space_of(space: &str) -> Inline {
    if space.contains(['\r', '\n']) {
        Inline::SoftBreak
    } else {
        Inline::Space
    }
}

/// Writes a value of the front matter as markup, for the template.
fn value(meta: &Meta) -> Doc {
    match meta {
        Meta::Inlines(inlines) => write::inlines(inlines, Wrap::Preserve).chomp(),
        Meta::Blocks(blocks) => write::blocks(blocks, Wrap::Preserve),
        Meta::String(string) => text(string),
        Meta::Bool(true) => literal("true"),
        Meta::List(list) => doc::hcat(list.iter().map(value)),
        Meta::Bool(false) | Meta::Map(_) => Doc::Empty,
    }
}

/// Returns text escaped to go inside a Typst string, as Pandoc put a
/// variable into the template as it was given.
fn escaped(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Splits a Markdown text into its YAML front matter and the rest, as
/// Pandoc does: the front matter is the lines between a first line of
/// `---`, which a blank line doesn't follow, and the next line of `---` or
/// `...`, which can end the text.
pub(crate) fn front_matter(text: &str) -> Option<(&str, &str)> {
    fn trimmed(line: &str) -> &str {
        line.trim_end_matches([' ', '\t', '\r', '\n'])
    }
    let mut lines = text.split_inclusive('\n').peekable();
    let first = lines.next()?;
    if !first.ends_with('\n') || trimmed(first) != "---" {
        return None;
    }
    // A blank line makes the first line a thematic break:
    if lines.peek().is_some_and(|line| trimmed(line).is_empty()) {
        return None;
    }
    let start = first.len();
    let mut offset = start;
    for line in lines {
        let end = offset;
        offset += line.len();
        if matches!(trimmed(line), "---" | "...") {
            return Some((&text[start..end], &text[offset..]));
        }
    }
    None
}

#[cfg(test)]
mod unit_tests {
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

    #[test]
    fn finds_front_matter() {
        assert_eq!(
            front_matter("---\nattach: a.pdf\n---\n# Title\n"),
            Some(("attach: a.pdf\n", "# Title\n"))
        );
        assert_eq!(
            front_matter("--- \na: 1\nb: 2\n...\n"),
            Some(("a: 1\nb: 2\n", ""))
        );
        assert_eq!(front_matter("---\na: 1\n---"), Some(("a: 1\n", "")));
        assert_eq!(front_matter("---\n---\nBody\n"), Some(("", "Body\n")));
        assert_eq!(
            front_matter("---\r\na: 1\r\n---\r\nBody\r\n"),
            Some(("a: 1\r\n", "Body\r\n"))
        );
        assert_eq!(front_matter("# Title\n---\na: 1\n---\n"), None);
        assert_eq!(front_matter("---\n\na: 1\n---\n"), None);
        assert_eq!(front_matter("---\n  \n---\n"), None);
        assert_eq!(front_matter("---\na: 1\n"), None);
        assert_eq!(front_matter("----\na: 1\n----\n"), None);
    }
}
