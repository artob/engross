// This is free and unencumbered software released into the public domain.

//! A document as Pandoc's AST has it, as much of it as engross reads from
//! Markdown, so that the filter and the writer work on what they worked on
//! in Pandoc, element for element.

use std::collections::BTreeMap;

/// A block element, named as Pandoc names it.
#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub(crate) enum Block {
    /// Inlines that aren't a paragraph, as in a tight list's item.
    Plain(Vec<Inline>),
    Para(Vec<Inline>),
    Header {
        level: usize,
        id: String,
        content: Vec<Inline>,
    },
    CodeBlock {
        class: Option<String>,
        code: String,
    },
    Raw(Format, String),
    BlockQuote(Vec<Block>),
    BulletList(Vec<Vec<Block>>),
    OrderedList {
        start: usize,
        /// Whether its numbers end in `)`, rather than `.`.
        paren: bool,
        items: Vec<Vec<Block>>,
    },
    HorizontalRule,
    Table(Table),
    /// A division with a class, as of a GFM alert, such as `warning`.
    Div {
        class: String,
        blocks: Vec<Block>,
    },
}

/// A table, as GFM has it: a row of headers, then rows of cells, each of
/// them blocks (none, if it's empty).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Table {
    pub(crate) aligns: Vec<Align>,
    pub(crate) head: Vec<Vec<Block>>,
    pub(crate) rows: Vec<Vec<Vec<Block>>>,
}

/// The alignment of a table's column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Align {
    Default,
    Left,
    Center,
    Right,
}

/// An inline element.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Inline {
    Str(String),
    Space,
    SoftBreak,
    LineBreak,
    Emph(Vec<Inline>),
    Strong(Vec<Inline>),
    Strikeout(Vec<Inline>),
    Code(String),
    Link {
        content: Vec<Inline>,
        url: String,
        title: String,
    },
    Image {
        alt: Vec<Inline>,
        url: String,
        title: String,
    },
    Note(Vec<Block>),
    Quoted(Quote, Vec<Inline>),
    Raw(Format, String),
    Span(Span, Vec<Inline>),
}

/// The kind of a quotation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Quote {
    Single,
    Double,
}

/// The format of raw markup.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Format {
    Html,
    Typst,
}

/// What a span marks.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Span {
    /// A `[bracketed placeholder]`.
    Placeholder,
    /// A `{{marker}}` of a field to sign with a signing service, of a kind
    /// such as `signature`.
    Field(String),
}

/// A value of the front matter, as Pandoc reads it: text as Markdown.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Meta {
    Map(BTreeMap<String, Meta>),
    List(Vec<Meta>),
    /// Text that is a paragraph.
    Inlines(Vec<Inline>),
    /// Text that is otherwise, such as several paragraphs.
    Blocks(Vec<Block>),
    /// A number, as it's written.
    String(String),
    Bool(bool),
}

impl Meta {
    /// Returns the text of a value, as Pandoc's `stringify` does.
    pub(crate) fn stringify(&self) -> String {
        match self {
            Meta::Map(map) => map.values().map(Meta::stringify).collect(),
            Meta::List(list) => list.iter().map(Meta::stringify).collect(),
            Meta::Inlines(inlines) => stringify(inlines),
            Meta::Blocks(blocks) => stringify_blocks(blocks),
            Meta::String(text) => text.clone(),
            Meta::Bool(value) => value.to_string(),
        }
    }
}

/// Returns the text of inlines, without their markup, as Pandoc's
/// `stringify` does: quotes as curly quotes, breaks as spaces, code as its
/// text, and nothing of notes and raw markup.
pub(crate) fn stringify(inlines: &[Inline]) -> String {
    let mut text = String::new();
    stringify_into(inlines, &mut text);
    text
}

fn stringify_into(inlines: &[Inline], text: &mut String) {
    for inline in inlines {
        match inline {
            Inline::Str(str) => text.push_str(str),
            Inline::Space | Inline::SoftBreak | Inline::LineBreak => text.push(' '),
            Inline::Code(code) => text.push_str(code),
            Inline::Emph(content)
            | Inline::Strong(content)
            | Inline::Strikeout(content)
            | Inline::Span(_, content)
            | Inline::Link { content, .. }
            | Inline::Image { alt: content, .. } => stringify_into(content, text),
            Inline::Quoted(quote, content) => {
                let (open, close) = match quote {
                    Quote::Single => ('‘', '’'),
                    Quote::Double => ('“', '”'),
                };
                text.push(open);
                stringify_into(content, text);
                text.push(close);
            },
            // A line break in HTML is a space, as Pandoc has it:
            Inline::Raw(Format::Html, html) if html.starts_with("<br") => text.push(' '),
            Inline::Note(_) | Inline::Raw(..) => {},
        }
    }
}

/// Returns the text of the inlines in blocks, as [`stringify`] does, with
/// nothing between blocks, as Pandoc's `stringify` has it.
pub(crate) fn stringify_blocks(blocks: &[Block]) -> String {
    let mut text = String::new();
    for block in blocks {
        match block {
            Block::Plain(inlines) | Block::Para(inlines) => stringify_into(inlines, &mut text),
            Block::Header { content, .. } => stringify_into(content, &mut text),
            Block::BlockQuote(blocks) | Block::Div { blocks, .. } => {
                text.push_str(&stringify_blocks(blocks))
            },
            Block::BulletList(items) | Block::OrderedList { items, .. } => {
                for item in items {
                    text.push_str(&stringify_blocks(item));
                }
            },
            Block::Table(table) => {
                for cell in table.head.iter().chain(table.rows.iter().flatten()) {
                    text.push_str(&stringify_blocks(cell));
                }
            },
            Block::CodeBlock { .. } | Block::Raw(..) | Block::HorizontalRule => {},
        }
    }
    text
}

/// Pandoc's JSON of blocks, to compare with what `pandoc -t json` gives.
#[cfg(test)]
pub(crate) fn to_json(document: &[Block]) -> serde_json::Value {
    use serde_json::{Value, json};
    fn attr(id: &str, classes: &[&str]) -> Value {
        json!([id, classes, []])
    }
    fn inlines(inlines: &[Inline]) -> Value {
        Value::Array(inlines.iter().map(inline).collect())
    }
    fn blocks(blocks: &[Block]) -> Value {
        Value::Array(blocks.iter().map(block).collect())
    }
    fn tag(t: &str) -> Value {
        json!({ "t": t })
    }
    fn with(t: &str, c: Value) -> Value {
        json!({ "t": t, "c": c })
    }
    fn inline(inline: &Inline) -> Value {
        match inline {
            Inline::Str(text) => with("Str", json!(text)),
            Inline::Space => tag("Space"),
            Inline::SoftBreak => tag("SoftBreak"),
            Inline::LineBreak => tag("LineBreak"),
            Inline::Emph(content) => with("Emph", inlines(content)),
            Inline::Strong(content) => with("Strong", inlines(content)),
            Inline::Strikeout(content) => with("Strikeout", inlines(content)),
            Inline::Code(code) => with("Code", json!([attr("", &[]), code])),
            // A link's classes, such as an autolink's `uri`, are left out,
            // since nothing that engross writes depends on them.
            Inline::Link {
                content,
                url,
                title,
            } => with(
                "Link",
                json!([attr("", &[]), inlines(content), [url, title]]),
            ),
            Inline::Image { alt, url, title } => {
                with("Image", json!([attr("", &[]), inlines(alt), [url, title]]))
            },
            Inline::Note(content) => with("Note", blocks(content)),
            Inline::Quoted(quote, content) => with(
                "Quoted",
                json!([
                    tag(match quote {
                        Quote::Single => "SingleQuote",
                        Quote::Double => "DoubleQuote",
                    }),
                    inlines(content)
                ]),
            ),
            Inline::Raw(format, text) => with("RawInline", json!([format_name(*format), text])),
            Inline::Span(span, content) => {
                let attr = match span {
                    Span::Placeholder => attr("", &["placeholder"]),
                    Span::Field(kind) => json!(["", ["field"], [["kind", kind]]]),
                };
                with("Span", json!([attr, inlines(content)]))
            },
        }
    }
    fn format_name(format: Format) -> &'static str {
        match format {
            Format::Html => "html",
            Format::Typst => "typst",
        }
    }
    fn cell(blocks_of: &[Block], align: Align) -> Value {
        json!([attr("", &[]), align_tag(align), 1, 1, blocks(blocks_of)])
    }
    fn align_tag(align: Align) -> Value {
        tag(match align {
            Align::Default => "AlignDefault",
            Align::Left => "AlignLeft",
            Align::Center => "AlignCenter",
            Align::Right => "AlignRight",
        })
    }
    fn block(block: &Block) -> Value {
        match block {
            Block::Plain(content) => with("Plain", inlines(content)),
            Block::Para(content) => with("Para", inlines(content)),
            Block::Header { level, id, content } => {
                with("Header", json!([level, attr(id, &[]), inlines(content)]))
            },
            Block::CodeBlock { class, code } => {
                let classes: Vec<&str> = class.iter().map(String::as_str).collect();
                with("CodeBlock", json!([attr("", &classes), code]))
            },
            Block::Raw(format, text) => with("RawBlock", json!([format_name(*format), text])),
            Block::BlockQuote(content) => with("BlockQuote", blocks(content)),
            Block::BulletList(items) => with(
                "BulletList",
                Value::Array(items.iter().map(|item| blocks(item)).collect()),
            ),
            Block::OrderedList {
                start,
                paren,
                items,
            } => with(
                "OrderedList",
                json!([
                    [
                        start,
                        tag("Decimal"),
                        tag(if *paren { "OneParen" } else { "Period" })
                    ],
                    items.iter().map(|item| blocks(item)).collect::<Vec<_>>()
                ]),
            ),
            Block::HorizontalRule => tag("HorizontalRule"),
            Block::Table(table) => {
                let row = |cells: &[Vec<Block>]| {
                    json!([
                        attr("", &[]),
                        cells
                            .iter()
                            .map(|blocks| cell(blocks, Align::Default))
                            .collect::<Vec<_>>()
                    ])
                };
                let colspecs: Vec<Value> = table
                    .aligns
                    .iter()
                    .map(|align| json!([align_tag(*align), tag("ColWidthDefault")]))
                    .collect();
                with(
                    "Table",
                    json!([
                        attr("", &[]),
                        [null, []],
                        colspecs,
                        [attr("", &[]), [row(&table.head)]],
                        [[
                            attr("", &[]),
                            0,
                            [],
                            table
                                .rows
                                .iter()
                                .map(|cells| row(cells))
                                .collect::<Vec<_>>()
                        ]],
                        [attr("", &[]), []]
                    ]),
                )
            },
            Block::Div {
                class,
                blocks: content,
            } => with("Div", json!([attr("", &[class]), blocks(content)])),
        }
    }
    blocks(document)
}
