// This is free and unencumbered software released into the public domain.

//! Writes elements as Typst markup, as Pandoc's Typst writer does with
//! smart punctuation on, as it is by default, and without highlighting the
//! code of a language.

use super::{
    ast::{Align, Block, Format, Inline, Quote, Table, stringify},
    doc::{Doc, blankline, brackets, cr, hang, hcat, literal, nest, parens, space, vcat, vsep},
};

/// How a soft line break in the Markdown is written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Wrap {
    /// As a line break, as `--wrap=preserve` has it.
    Preserve,
    /// As a space, as `--wrap=none` has it.
    None,
}

/// Writes blocks, one above another.
pub(crate) fn blocks(blocks: &[Block], wrap: Wrap) -> Doc {
    vcat(blocks.iter().map(|block| self::block(block, wrap)))
}

fn block(block: &Block, wrap: Wrap) -> Doc {
    match block {
        Block::Plain(content) => inlines(content, wrap),
        Block::Para(content) => inlines(content, wrap).above(blankline()),
        Block::Header { level, id, content } => {
            (Doc::from("=".repeat(*level).as_str()) + space() + inlines(content, wrap)).nowrap()
                + cr()
                + label(id, false)
        },
        Block::Raw(Format::Typst, text) => literal(text),
        Block::Raw(..) => Doc::Empty,
        Block::CodeBlock { class, code } => {
            let mut longest = 0;
            let mut current = 0;
            for c in code.chars() {
                if c == '`' {
                    current += 1;
                    longest = longest.max(current);
                } else {
                    current = 0;
                }
            }
            let fence = "`".repeat(3.max(longest + 1));
            let lang = class.as_deref().map_or(Doc::Empty, literal);
            literal(&fence) + lang + cr() + literal(code) + cr() + literal(&fence) + blankline()
        },
        Block::BlockQuote(content) => Doc::from("#quote(block: true)[")
            .above(blocks(content, wrap).chomp())
            .above("]".into())
            .above(blankline()),
        Block::HorizontalRule => blankline() + "#divider()".into() + blankline(),
        Block::BulletList(items) => list(items, "-", wrap).above(blankline()),
        Block::OrderedList {
            start,
            paren,
            items,
        } => {
            let list = list(items, "+", wrap);
            let list = if *start == 1 && !paren {
                list
            } else {
                let numbering = if *paren { "1)" } else { "1." };
                let set = Doc::from("#set enum")
                    + parens(
                        Doc::from("numbering: ")
                            + quoted(numbering)
                            + ", start: ".into()
                            + literal(&start.to_string()),
                    );
                Doc::from("#block[")
                    .above(set)
                    .above(list)
                    .above("]".into())
            };
            list.above(blankline())
        },
        Block::Table(table) => self::table(table, wrap),
        Block::Div {
            blocks: content, ..
        } => Doc::from("#block[")
            .above(blocks(content, wrap))
            .above("]".into()),
    }
}

/// Writes the items of a list, each after its marker.
fn list(items: &[Vec<Block>], marker: &str, wrap: Wrap) -> Doc {
    let tight = items
        .iter()
        .all(|item| matches!(item.first(), None | Some(Block::Plain(_))));
    let items = items
        .iter()
        .map(|item| hang(2, Doc::from(marker) + space(), blocks(item, wrap)).chomp());
    if tight { vcat(items) } else { vsep(items) }
}

/// Writes a table, in a figure, as the writer does one that the filter
/// leaves be, in a list or a quote.
fn table(table: &Table, wrap: Wrap) -> Doc {
    let comma_separated = |docs: Vec<Doc>| {
        let mut joined = Doc::Empty;
        for (index, doc) in docs.into_iter().enumerate() {
            if index > 0 {
                joined = joined + ", ".into();
            }
            joined = joined + doc;
        }
        joined
    };
    let row = |cells: &[Vec<Block>]| {
        comma_separated(
            cells
                .iter()
                .map(|cell| brackets(blocks(cell, wrap)))
                .collect(),
        ) + ",".into()
    };
    let aligns = table
        .aligns
        .iter()
        .map(|align| match align {
            Align::Left => "left,",
            Align::Right => "right,",
            Align::Center => "center,",
            Align::Default => "auto,",
        })
        .collect::<String>();
    let header =
        (Doc::from("table.header") + parens(nest(2, vcat([row(&table.head)]))) + ",".into())
            .above("table.hline(),".into());
    let body = vcat(table.rows.iter().map(|cells| row(cells)));
    let inner = Doc::from("columns: ") + literal(&table.aligns.len().to_string()) + ",".into();
    let inner = inner
        .above(Doc::from("align: ") + parens(literal(&aligns)) + ",".into())
        .above(header)
        .above(body);
    let typst_table = Doc::from("table(").above(nest(2, inner)).above(")".into());
    Doc::from("#figure(")
        .above(nest(
            2,
            (Doc::from("align(center)[") + "#".into() + typst_table + "]".into())
                .above(", kind: table".into())
                .above(")".into()),
        ))
        .above(blankline())
}

/// Writes inlines, one after another.
pub(crate) fn inlines(content: &[Inline], wrap: Wrap) -> Doc {
    hcat(
        escape_parens(content)
            .iter()
            .map(|inline| self::inline(inline, wrap)),
    )
}

/// Puts a backslash before a parenthesis that begins text right after an
/// element, rather than a space, so that Typst doesn't take it for the
/// arguments of a call, as in `#emph[a](b)`.
fn escape_parens(content: &[Inline]) -> Vec<Inline> {
    let mut escaped = Vec::with_capacity(content.len());
    let mut index = 0;
    while index < content.len() {
        let inline = &content[index];
        if matches!(
            inline,
            Inline::Space | Inline::SoftBreak | Inline::LineBreak
        ) && index + 1 < content.len()
        {
            escaped.push(inline.clone());
            escaped.push(content[index + 1].clone());
            index += 2;
            continue;
        }
        if let Inline::Str(text) = inline
            && text.starts_with('(')
        {
            escaped.push(Inline::Raw(Format::Typst, "\\".into()));
        }
        escaped.push(inline.clone());
        index += 1;
    }
    escaped
}

fn inline(inline: &Inline, wrap: Wrap) -> Doc {
    match inline {
        Inline::Str(text) => escape(text),
        Inline::Space => space(),
        Inline::SoftBreak => match wrap {
            Wrap::Preserve => cr(),
            Wrap::None => space(),
        },
        Inline::LineBreak => space() + "\\".into() + space(),
        Inline::Code(code) if code.contains('`') => Doc::from("#raw(") + quoted(code) + ")".into(),
        Inline::Code(code) => Doc::from("`") + literal(code) + "`".into(),
        Inline::Raw(Format::Typst, text) => literal(text),
        Inline::Raw(..) => Doc::Empty,
        Inline::Emph(content) => styled("#emph", content, wrap),
        Inline::Strong(content) => styled("#strong", content, wrap),
        Inline::Strikeout(content) => styled("#strike", content, wrap),
        Inline::Span(_, content) => inlines(content, wrap),
        Inline::Quoted(quote, content) => {
            let mark = match quote {
                Quote::Single => "'",
                Quote::Double => "\"",
            };
            Doc::from(mark) + inlines(content, wrap) + mark.into()
        },
        Inline::Link { content, url, .. } => {
            let destination = match url.strip_prefix('#') {
                Some(id) => label(id, true),
                None => quoted(url),
            };
            let text = if *content == [Inline::Str(url.clone())] {
                Doc::Empty
            } else {
                brackets(inlines(content, wrap)).nowrap()
            };
            Doc::from("#link") + parens(destination) + text
        },
        Inline::Image { alt, url, .. } => {
            let alt = if alt.is_empty() {
                Doc::Empty
            } else {
                Doc::from(", alt: ") + quoted(&stringify(alt))
            };
            let image = Doc::from("image") + parens(quoted(&unescape_url(url)) + alt);
            Doc::from("#box") + parens(image)
        },
        Inline::Note(content) => Doc::from("#footnote") + brackets(blocks(content, wrap).chomp()),
    }
}

/// Writes inlines in a call such as `#emph[...]`, where a backslash that
/// would escape the first character at the start of a line escapes it in
/// any case.
fn styled(function: &str, content: &[Inline], wrap: Wrap) -> Doc {
    Doc::from(function) + brackets(escape_initial(inlines(content, wrap)))
}

fn escape_initial(doc: Doc) -> Doc {
    match doc {
        Doc::Concat(first, second) => Doc::Concat(Box::new(escape_initial(*first)), second),
        Doc::AfterBreak(text) if text == "\\" => Doc::Text(text),
        doc => doc,
    }
}

/// Writes text as Typst markup, with a backslash before each character
/// that Typst would take for markup.
pub(crate) fn escape(text: &str) -> Doc {
    let mut chars = text.chars();
    let prefix = match chars.next() {
        // A semicolon could end an expression before it, and a dot could
        // continue one:
        Some(';') => Doc::Text("\\".into()),
        Some('.') if chars.next().is_some() => Doc::Text("\\".into()),
        // At the start of a line, these would begin a list or a heading:
        Some('/' | '+' | '-' | '=') => Doc::AfterBreak("\\".into()),
        _ if is_ordered_list_marker(text) => Doc::AfterBreak("\\".into()),
        _ => Doc::Empty,
    };
    let mut escaped = String::with_capacity(text.len());
    let mut last = '\n';
    for c in text.chars() {
        match c {
            '\u{a0}' => escaped.push('~'),
            '’' => escaped.push('\''),
            '—' => escaped.push_str("---"),
            '–' => escaped.push_str("--"),
            '\'' | '"' | '[' | ']' | '#' | '<' | '>' | '@' | '$' | '\\' | '`' | '_' | '*' | '~' => {
                escaped.push('\\');
                escaped.push(c);
            },
            '-' | '?' if last == '-' => {
                escaped.push('\\');
                escaped.push(c);
            },
            '.' if last == '.' => escaped.push_str("\\."),
            '/' if last == '/' => escaped.push_str("\\/"),
            c => escaped.push(c),
        }
        last = c;
    }
    prefix + literal(&escaped)
}

/// Returns whether text is the number of an item of an ordered list, such
/// as `1.`.
fn is_ordered_list_marker(text: &str) -> bool {
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && &text[digits..] == "."
}

/// Writes text as a Typst string.
pub(crate) fn quoted(text: &str) -> Doc {
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    Doc::from("\"") + literal(&escaped) + "\"".into()
}

/// Writes a label, as `<id>` where Typst allows it.
fn label(id: &str, argument: bool) -> Doc {
    if id.is_empty() {
        return Doc::Empty;
    }
    let id = unescape_url(id);
    if id
        .chars()
        .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':'))
    {
        Doc::from("<") + literal(&id) + ">".into()
    } else if argument {
        Doc::from("label") + parens(quoted(&id))
    } else {
        Doc::from("#label") + parens(quoted(&id))
    }
}

/// Decodes the escaped bytes of a URL, such as `%20`.
fn unescape_url(url: &str) -> String {
    let bytes = url.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let hex = |at: usize| bytes.get(at).and_then(|&byte| (byte as char).to_digit(16));
        match (bytes[index], hex(index + 1), hex(index + 2)) {
            (b'%', Some(high), Some(low)) => {
                decoded.push((high * 16 + low) as u8);
                index += 3;
            },
            (byte, ..) => {
                decoded.push(byte);
                index += 1;
            },
        }
    }
    String::from_utf8_lossy(&decoded).into()
}
