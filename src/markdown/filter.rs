// This is free and unencumbered software released into the public domain.

//! Turns a document into calls to the Typst functions that `document.typ`
//! defines, as the Lua filter that engross gave Pandoc did, step for step:
//! the steps change what the later ones see, and their order is the order
//! of the open placeholders and the fields that engross reports.
//!
//! The Markdown conventions that it recognizes are these. A `[bracketed
//! phrase]` is a placeholder, which a value fills in, or which stays open.
//! A paragraph that is nothing but a placeholder is a drafting note. A
//! paragraph of "Label: value" lines is a signature block when its first
//! label is "Signature:", and a form to fill in when it has placeholders
//! or fields; a `{{marker}}`, such as `{{signature}}`, is a field to sign
//! with a signing service. The first-level heading is the title; a
//! second-level heading is a section, an article, or an attachment such
//! as an exhibit. A paragraph may be a numbered clause, or begin with a
//! lead-in such as "Whereas,".

use super::{
    ast::{Align, Block, Format, Inline, Meta, Span, Table, stringify, stringify_blocks},
    doc::render,
    write::{self, Wrap},
};
use std::collections::BTreeMap;

/// The fields that a signer fills in when signing with a signing service
/// that finds them by their markers' text, by the names of their markers.
const FIELDS: &[&str] = &["signature", "initials", "name", "date"];

/// Paragraph openings that are set in bold, as in a board consent.
const LEAD_INS: &[&str] = &[
    "Whereas,",
    "Resolved,",
    "Resolved Further,",
    "Further Resolved,",
    "Now, Therefore,",
    "In Witness Whereof,",
    "WHEREAS,",
    "RESOLVED,",
    "RESOLVED FURTHER,",
    "FURTHER RESOLVED,",
    "NOW, THEREFORE,",
    "IN WITNESS WHEREOF,",
];

/// Second-level headings that begin a new page with a centered title.
const ATTACHMENTS: &[&str] = &["Exhibit", "Schedule", "Annex", "Appendix", "Attachment"];

/// Endings of a title that name a company, which goes on a line of its own.
const COMPANY_ENDINGS: &[&str] = &[
    "Corporation",
    "Corp.",
    "Inc.",
    "Incorporated",
    "LLC",
    "L.L.C.",
    "LP",
    "L.P.",
    "Ltd.",
    "Limited",
    "Company",
];

/// What the filter makes of a document.
#[derive(Debug)]
pub(crate) struct Filtered {
    /// The top-level blocks, most of them Typst markup.
    pub(crate) blocks: Vec<Block>,
    /// The text of the title, for the PDF's metadata.
    pub(crate) title: String,
    /// The document style: "formal", "plain", or "certificate".
    pub(crate) style: String,
    /// The placeholders that are still open, in the order of the filter.
    pub(crate) open: Vec<String>,
    /// The kinds of the fields, in document order.
    pub(crate) fields: Vec<String>,
}

/// Runs the filter on a document and its front matter, filling in the
/// placeholders whose normalized text `fill` has a value for. Fails with
/// what is wrong with the document's field markers, if anything is.
pub(crate) fn filter(
    blocks: Vec<Block>,
    meta: &mut BTreeMap<String, Meta>,
    fill: &BTreeMap<String, String>,
) -> Result<Filtered, Vec<String>> {
    let filter = Filter {
        fill: fill
            .iter()
            .map(|(key, value)| (normalize(key), value.clone()))
            .collect(),
        ..Default::default()
    };
    filter.run(blocks, meta)
}

/// A top-level block, or what the filter sets apart of one.
enum Top {
    Block(Block),
    Note {
        body: String,
    },
    Form {
        lines: String,
    },
    Signature {
        sign: String,
        signer: String,
        lines: String,
    },
}

#[derive(Default)]
struct Filter {
    fill: BTreeMap<String, String>,
    open: Vec<String>,
    style: String,
    fields: Vec<String>,
    problems: Vec<String>,
    /// The label of the last clause lettered as `(h)`, to tell the letter
    /// `(i)` from the numeral.
    previous_letter: Option<String>,
}

impl Filter {
    fn run(
        mut self,
        mut blocks: Vec<Block>,
        meta: &mut BTreeMap<String, Meta>,
    ) -> Result<Filtered, Vec<String>> {
        // Find the placeholders, fill in those that have a value, and set
        // apart the drafting notes and the signature blocks and forms,
        // whose placeholders become blanks to fill in by hand.
        walk_lists(meta, &mut blocks, &mut mark_placeholders);
        let fill = &self.fill;
        walk_elements(meta, &mut blocks, &mut |inline| match inline {
            Inline::Span(Span::Placeholder, ref content) => {
                match fill.get(&normalize(&stringify(content))) {
                    Some(value) => Ok(vec![Inline::Str(value.clone())]),
                    None => Err(inline),
                }
            },
            inline => Err(inline),
        });

        // Find the fields to sign with a signing service, which needs a
        // document to have a signature among them.
        let (fields, problems) = (&mut self.fields, &mut self.problems);
        walk_lists(meta, &mut blocks, &mut |inlines| {
            mark_fields(inlines, fields, problems)
        });
        if let Some(first) = self.fields.first()
            && !self.fields.iter().any(|kind| kind == "signature")
        {
            self.problems.push(format!(
                "it has a {{{{{first}}}}} to fill in, but no {{{{signature}}}}"
            ));
        }
        if !self.problems.is_empty() {
            return Err(self.problems);
        }
        let mut tops: Vec<Top> = Vec::with_capacity(blocks.len());
        let mut signed = false;
        for block in blocks {
            let top = match block {
                Block::Para(content) => {
                    match self.note_of(&content).or_else(|| field_block(&content)) {
                        Some(top) => top,
                        None => Top::Block(Block::Para(content)),
                    }
                },
                block => Top::Block(block),
            };
            signed |= matches!(top, Top::Signature { .. });
            tops.push(top);
        }
        let mut blocks: Vec<Block> = Vec::new();
        let open = &mut self.open;
        walk_tops(meta, &mut tops, &mut |inline| match inline {
            Inline::Span(Span::Placeholder, content) => {
                open.push(stringify(&content));
                Ok(vec![raw_inline(format!(
                    "#placeholder[{}]",
                    typst(&content)
                ))])
            },
            inline => Err(inline),
        });
        walk_tops(meta, &mut tops, &mut |inline| match inline {
            Inline::Span(Span::Field(kind), _) => {
                Ok(vec![raw_inline(format!("#field(\"{kind}\")"))])
            },
            inline => Err(inline),
        });

        // Keep a short link on one line, rather than break it at a dot or
        // slash.
        walk_tops(meta, &mut tops, &mut |inline| match inline {
            Inline::Link { ref content, .. } if stringify(content).len() <= 40 => Ok(vec![
                raw_inline("#box[".into()),
                inline,
                raw_inline("]".into()),
            ]),
            inline => Err(inline),
        });

        // Choose the style.
        let heading = tops
            .iter()
            .find_map(|top| match top {
                Top::Block(Block::Header {
                    level: 1, content, ..
                }) => Some(stringify(content)),
                _ => None,
            })
            .unwrap_or_default();
        self.style = match meta.get("style") {
            Some(style) => style.stringify(),
            None if heading.ends_with("Stock Certificate")
                || heading.ends_with("Unit Certificate")
                || heading.ends_with("Share Certificate") =>
            {
                "certificate".into()
            },
            None if signed => "formal".into(),
            None => "plain".into(),
        };

        // Typeset the top-level blocks.
        let mut kinds: Vec<&str> = Vec::new();
        let mut face = true;
        let mut signatures = 0;
        let followed_by_signature: Vec<bool> = (0..tops.len())
            .map(|index| matches!(tops.get(index + 1), Some(Top::Signature { .. })))
            .collect();
        for (index, top) in tops.into_iter().enumerate() {
            match top {
                Top::Block(Block::Header {
                    level: 1, content, ..
                }) => {
                    blocks.push(title(&content));
                    kinds.push("title");
                },
                Top::Block(Block::Header {
                    level: 2, content, ..
                }) => {
                    face = false;
                    for block in self.section(content) {
                        blocks.push(block);
                        kinds.push("heading");
                    }
                },
                Top::Block(Block::Header { level, content, .. }) => {
                    blocks.push(Block::Header {
                        level,
                        id: String::new(),
                        content,
                    });
                    kinds.push("heading");
                },
                Top::Note { body } => {
                    blocks.push(raw(format!("#note[{body}]")));
                    kinds.push("note");
                },
                Top::Form { lines } => {
                    blocks.push(raw(format!("#form({lines})")));
                    kinds.push("form");
                },
                Top::Signature {
                    sign,
                    signer,
                    lines,
                } => {
                    let mut caption = "none".to_string();
                    if kinds.last() == Some(&"caption-held")
                        && let Some(Block::Para(content)) = blocks.pop()
                    {
                        caption = format!("[{}]", typst(&content));
                        kinds.pop();
                    }
                    let mut text = format!(
                        "#signature(caption: {caption}, sign: {sign}, signer: {signer}, {lines})"
                    );
                    signatures += 1;
                    // Keep the first signature block on the page of the
                    // sentence that introduces it.
                    if signatures == 1
                        && kinds.last() == Some(&"p")
                        && let Some(Block::Raw(_, previous)) = blocks.last()
                        && previous.len() < 900
                    {
                        text = format!("#block(breakable: false)[\n{previous}\n\n{text}\n]");
                        blocks.pop();
                        kinds.pop();
                    }
                    blocks.push(raw(text));
                    kinds.push("signature");
                },
                Top::Block(Block::Para(content)) => {
                    if is_bold_only(&content) && followed_by_signature[index] {
                        blocks.push(Block::Para(content));
                        kinds.push("caption-held");
                    } else {
                        let (block, kind) = self.paragraph(&content, face);
                        blocks.push(block);
                        kinds.push(kind);
                    }
                },
                Top::Block(Block::Table(table)) => {
                    blocks.push(table_of(&table));
                    kinds.push("table");
                },
                Top::Block(Block::Raw(Format::Html, html)) if is_pagebreak(&html) => {
                    blocks.push(raw("#pagebreak(weak: true)".into()));
                    kinds.push("pagebreak");
                },
                Top::Block(block) => {
                    blocks.push(block);
                    kinds.push("other");
                },
            }
        }

        let open = self.open.iter().map(|text| collapse(text)).collect();
        Ok(Filtered {
            blocks,
            title: heading,
            style: self.style,
            open,
            fields: self.fields,
        })
    }

    /// A paragraph that is nothing but a placeholder is a drafting note.
    fn note_of(&mut self, content: &[Inline]) -> Option<Top> {
        match content {
            [Inline::Span(Span::Placeholder, inner)] => {
                self.open.push(stringify(inner));
                Some(Top::Note { body: typst(inner) })
            },
            _ => None,
        }
    }

    /// Typesets a top-level paragraph, and says what kind it is.
    fn paragraph(&mut self, inlines: &[Inline], face: bool) -> (Block, &'static str) {
        let text = stringify(inlines);
        let breaks = inlines.contains(&Inline::LineBreak);
        if self.style == "certificate" && face && !breaks && text.len() <= 64 {
            return (raw(format!("#centered[{}]", typst(inlines))), "centered");
        }
        if is_bold_only(inlines) {
            return (raw(format!("#caption[{}]", typst(inlines))), "caption");
        }
        if text.contains("___") {
            return (raw(format!("#ragged[{}]", typst(inlines))), "p");
        }
        if self.style == "plain" || self.style == "certificate" || breaks {
            return (raw(format!("#p(0)[{}]", typst(inlines))), "p");
        }
        if let Some((phrase, rest)) = lead_in(inlines) {
            let phrase = typst(&[Inline::Str(phrase.into())]);
            return (
                raw(format!("#p(1)[#strong[{phrase}] {}]", typst(rest))),
                "p",
            );
        }
        if let Some((level, label)) = self.clause_of(inlines) {
            let label = typst(&[Inline::Str(label)]);
            let rest = typst(&inlines[2..]);
            return (
                raw(format!("#clause({level}, [{label}])[{rest}]")),
                "clause",
            );
        }
        (raw(format!("#p(1)[{}]", typst(inlines))), "p")
    }

    /// Returns the level and the label of a numbered clause, such as "2.1",
    /// "(a)", "(ii)", or the "A." of a recital.
    fn clause_of(&mut self, inlines: &[Inline]) -> Option<(u8, String)> {
        let [Inline::Str(label), Inline::Space | Inline::SoftBreak, ..] = inlines else {
            return None;
        };
        let parenthesized = label
            .strip_prefix('(')
            .and_then(|label| label.strip_suffix(')'))
            .filter(|inner| !inner.is_empty());
        if is_decimal(label) || is_letter(label) {
            self.previous_letter = None;
            Some((1, label.clone()))
        } else if parenthesized.is_some_and(|inner| inner.bytes().all(|b| b.is_ascii_digit())) {
            Some((2, label.clone()))
        } else if parenthesized.is_some_and(|inner| inner.bytes().all(|b| b.is_ascii_lowercase())) {
            let follows = match label.as_str() {
                "(i)" => Some("(h)"),
                "(v)" => Some("(u)"),
                "(x)" => Some("(w)"),
                _ => None,
            };
            let roman = parenthesized
                .is_some_and(|inner| inner.bytes().all(|b| b"ivx".contains(&b)))
                && !(follows.is_some() && follows == self.previous_letter.as_deref());
            if roman {
                return Some((3, label.clone()));
            }
            self.previous_letter = Some(label.clone());
            Some((2, label.clone()))
        } else {
            None
        }
    }

    /// Typesets a second-level heading.
    fn section(&self, content: Vec<Inline>) -> Vec<Block> {
        let text = stringify(&content);
        for kind in ATTACHMENTS {
            if let Some((label, rest)) = labeled(&text, kind) {
                let label = typst(&[Inline::Str(label.into())]);
                let rest = typst(&[Inline::Str(rest.into())]);
                return vec![raw(format!("#attachment([{label}], [{rest}])"))];
            }
        }
        if let Some((label, rest)) = labeled(&text, "Article") {
            let label = typst(&[Inline::Str(label.into())]);
            let rest = typst(&[Inline::Str(rest.into())]);
            return vec![raw(format!("#article([{label}], [{rest}])"))];
        }
        let header = Block::Header {
            level: 2,
            id: String::new(),
            content,
        };
        if self.style == "certificate" {
            vec![raw("#pagebreak(weak: true)".into()), header]
        } else {
            vec![header]
        }
    }
}

/// Returns text as Typst markup, as the filter wrote it with Pandoc's Typst
/// writer: soft line breaks as spaces, and without spaces at the end.
fn typst(inlines: &[Inline]) -> String {
    if inlines.is_empty() {
        return String::new();
    }
    let text = render(write::inlines(inlines, Wrap::None));
    text.trim_end_matches(is_lua_space).into()
}

/// Returns blocks as Typst markup, as [`typst`] does inlines.
fn typst_blocks(blocks: &[Block]) -> String {
    if blocks.is_empty() {
        return String::new();
    }
    let text = render(write::blocks(blocks, Wrap::None));
    text.trim_end_matches(is_lua_space).into()
}

fn raw(text: String) -> Block {
    Block::Raw(Format::Typst, text)
}

fn raw_inline(text: String) -> Inline {
    Inline::Raw(Format::Typst, text)
}

/// Whether a character is a space to a Lua pattern, `%s`.
fn is_lua_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\u{b}' | '\u{c}' | '\r')
}

/// Returns text with each run of spaces as one, as `text:gsub('%s+', ' ')`
/// does.
fn collapse(text: &str) -> String {
    let mut collapsed = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        if is_lua_space(c) {
            if !space {
                collapsed.push(' ');
            }
            space = true;
        } else {
            collapsed.push(c);
            space = false;
        }
    }
    collapsed
}

/// Returns text with its runs of spaces as one, without spaces at its
/// ends, in lowercase, to look up the value of a placeholder by.
fn normalize(text: &str) -> String {
    text.split(is_lua_space)
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

/// Returns text as a Typst string.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Wraps each [bracketed placeholder] in a span.
fn mark_placeholders(inlines: Vec<Inline>) -> Vec<Inline> {
    let mut out = Vec::new();
    let mut inside: Option<Vec<Inline>> = None;
    for inline in inlines {
        let Inline::Str(text) = inline else {
            inside.as_mut().unwrap_or(&mut out).push(inline);
            continue;
        };
        let mut pos = 0;
        loop {
            let bracket = if inside.is_some() { ']' } else { '[' };
            let Some(at) = text[pos..].find(bracket).map(|at| pos + at) else {
                break;
            };
            let before = &text[pos..at];
            if !before.is_empty() {
                inside
                    .as_mut()
                    .unwrap_or(&mut out)
                    .push(Inline::Str(before.into()));
            }
            match inside.take() {
                Some(content) => out.push(Inline::Span(Span::Placeholder, content)),
                None => inside = Some(Vec::new()),
            }
            pos = at + 1;
        }
        let rest = &text[pos..];
        if !rest.is_empty() {
            inside
                .as_mut()
                .unwrap_or(&mut out)
                .push(Inline::Str(rest.into()));
        }
    }
    // An opening bracket that is never closed stays as it is.
    if let Some(content) = inside {
        out.push(Inline::Str("[".into()));
        out.extend(content);
    }
    out
}

/// Whether text has a brace of a marker.
fn has_brace(text: &str) -> bool {
    text.contains("{{") || text.contains("}}")
}

/// Whether text has a whole marker, as `text:find('{{[^}]*}}')` finds.
fn has_marker(text: &str) -> bool {
    text.match_indices("{{").any(|(at, _)| {
        let rest = &text[at + 2..];
        rest.find('}')
            .is_some_and(|end| rest[end..].starts_with("}}"))
    })
}

/// Splits text at its first marker, into the text before it, its name, and
/// the text after it, as `text:match('^(.-){{%s*([^%s}]*)%s*}}(.*)$')`.
fn split_marker(text: &str) -> Option<(&str, &str, &str)> {
    text.match_indices("{{").find_map(|(at, _)| {
        let rest = &text[at + 2..];
        let name_start = rest.len() - rest.trim_start_matches(is_lua_space).len();
        let rest = &rest[name_start..];
        let name_end = rest
            .find(|c: char| is_lua_space(c) || c == '}')
            .unwrap_or(rest.len());
        let name = &rest[..name_end];
        let after = rest[name_end..].trim_start_matches(is_lua_space);
        after
            .strip_prefix("}}")
            .map(|after| (&text[..at], name, after))
    })
}

/// Wraps each {{marker}} in a span. A marker may have spaces inside its
/// braces. A signing service rejects a PDF that has an unknown marker or
/// an unclosed one, so they are problems here.
fn mark_fields(
    inlines: Vec<Inline>,
    fields: &mut Vec<String>,
    problems: &mut Vec<String>,
) -> Vec<Inline> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < inlines.len() {
        let Inline::Str(first) = &inlines[i] else {
            out.push(inlines[i].clone());
            i += 1;
            continue;
        };
        if !has_brace(first) {
            out.push(inlines[i].clone());
            i += 1;
            continue;
        }
        // Take in the words that follow, up to the one that closes a marker.
        let mut text = first.clone();
        let mut j = i;
        while text.contains("{{") && !has_marker(&text) {
            match inlines.get(j + 1) {
                Some(Inline::Str(word)) => text.push_str(word),
                Some(Inline::Space) => text.push(' '),
                _ => break,
            }
            j += 1;
            if j - i > 12 {
                break;
            }
        }
        if !has_marker(&text) {
            text = first.clone();
            j = i;
        }
        let mut rest = text.as_str();
        while let Some((before, name, after)) = split_marker(rest) {
            let kind = name.to_ascii_lowercase();
            if !before.is_empty() {
                out.push(Inline::Str(before.into()));
            }
            if FIELDS.contains(&kind.as_str()) {
                fields.push(kind.clone());
                out.push(Inline::Span(Span::Field(kind), Vec::new()));
            } else {
                problems.push(format!(
                    "unknown marker {{{{{name}}}}}: the markers are {{{{signature}}}}, \
                     {{{{initials}}}}, {{{{name}}}}, and {{{{date}}}}"
                ));
            }
            rest = after;
        }
        if has_brace(rest) {
            problems.push(format!(
                "a marker isn't closed, or runs across lines: {rest}"
            ));
        } else if !rest.is_empty() {
            out.push(Inline::Str(rest.into()));
        }
        i = j + 1;
    }
    out
}

fn is_placeholder(inline: &Inline) -> bool {
    matches!(inline, Inline::Span(Span::Placeholder, _))
}

fn is_field(inline: &Inline) -> bool {
    matches!(inline, Inline::Span(Span::Field(_), _))
}

/// Whether inlines have a placeholder or a field, at any depth.
fn has_blank(inlines: &[Inline]) -> bool {
    let mut found = false;
    let mut inlines = inlines.to_vec();
    walk_inline_elements(&mut inlines, &mut |inline| {
        found |= is_placeholder(&inline) || is_field(&inline);
        Err(inline)
    });
    found
}

/// Splits a paragraph into its lines, at the hard line breaks.
fn lines_of(inlines: &[Inline]) -> Vec<&[Inline]> {
    inlines
        .split(|inline| *inline == Inline::LineBreak)
        .collect()
}

/// Returns the label of a "Label: value" line and the inlines of its value.
fn field_of(line: &[Inline]) -> Option<(&[Inline], &[Inline])> {
    for (index, inline) in line.iter().enumerate() {
        match inline {
            Inline::Str(text) if text.ends_with(':') => {
                let mut value = &line[index + 1..];
                while let [Inline::Space | Inline::SoftBreak, rest @ ..] = value {
                    value = rest;
                }
                return Some((&line[..=index], value));
            },
            Inline::Str(_) | Inline::Space | Inline::SoftBreak => {},
            _ => return None,
        }
    }
    None
}

/// Returns inlines with their placeholders and fields as blanks: each
/// placeholder as the markup that `blank` gives, and each field as one
/// that runs to the end of its line.
fn blanked(inlines: &[Inline], blank: &str) -> String {
    let mut inlines = inlines.to_vec();
    walk_inline_elements(&mut inlines, &mut |inline| match inline {
        Inline::Span(Span::Placeholder, _) => Ok(vec![raw_inline(blank.into())]),
        Inline::Span(Span::Field(kind), _) => {
            Ok(vec![raw_inline(format!("#field(\"{kind}\", width: 1fr)"))])
        },
        inline => Err(inline),
    });
    typst(&inlines)
}

/// A paragraph of "Label: value" lines is a signature block when its first
/// label is "Signature:", and a form to fill in when it has placeholders or
/// fields. In either, a placeholder is a blank, and a field runs to the end
/// of its line.
///
/// A signature block whose "Signature:" is a placeholder is signed offline,
/// by the party that its "Name:" line names. Its rule and its blanks are
/// marked with that name and with the label of their line, so that
/// `engross --sign NAME` finds where to sign.
fn field_block(content: &[Inline]) -> Option<Top> {
    let lines = lines_of(content);
    if lines.len() < 2 {
        return None;
    }
    let (label, first) = field_of(lines[0])?;
    let signature = normalize(&stringify(label)) == "signature:";
    if !signature && !has_blank(content) {
        return None;
    }

    // The name of the party who signs the block offline, if any.
    let mut signer = None;
    if signature && (first.is_empty() || (first.len() == 1 && is_placeholder(&first[0]))) {
        for line in &lines {
            if let Some((name, value)) = field_of(line)
                && normalize(&stringify(name)) == "name:"
                && !value.is_empty()
                && !has_blank(value)
            {
                signer = Some(quoted(&stringify(value)));
            }
        }
    }

    let mut rendered = Vec::new();
    let mut sign = "none".to_string();
    for (index, line) in lines.iter().enumerate() {
        let field = field_of(line);
        if signature && index == 0 {
            let value = field.map_or(&[][..], |(_, value)| value);
            match value {
                // The field stands on the rule to sign over, and is as wide.
                [Inline::Span(Span::Field(kind), _)] => {
                    sign = format!("[#field(\"{kind}\", width: 100%)]");
                },
                [Inline::Span(Span::Placeholder, _)] | [] => {},
                value => sign = format!("[{}]", blanked(value, "#blank()")),
            }
        } else {
            // A blank of the signer's, marked with the label of its line.
            let blank = match (&signer, field) {
                (Some(signer), Some((name, _))) => {
                    let kind = normalize(&stringify(name));
                    let kind = quoted(kind.strip_suffix(':').unwrap_or(&kind));
                    format!("#blank(mark: ({kind}, {signer}))")
                },
                _ => "#blank()".into(),
            };
            rendered.push(format!("[{}]", blanked(line, &blank)));
        }
    }
    let lines = rendered.join(", ") + ",";
    Some(if signature {
        Top::Signature {
            sign,
            signer: signer.unwrap_or_else(|| "none".into()),
            lines,
        }
    } else {
        Top::Form { lines }
    })
}

fn is_bold_only(inlines: &[Inline]) -> bool {
    matches!(inlines, [Inline::Strong(_)])
}

/// Returns the lead-in that a paragraph begins with, in bold, and the rest.
fn lead_in(inlines: &[Inline]) -> Option<(&'static str, &[Inline])> {
    LEAD_INS.iter().find_map(|phrase| {
        let words: Vec<&str> = phrase.split(' ').collect();
        let mut at = 0;
        for (index, word) in words.iter().enumerate() {
            match inlines.get(at) {
                Some(Inline::Str(text)) if text == word => {},
                _ => return None,
            }
            at += 1;
            if index + 1 < words.len() {
                match inlines.get(at) {
                    Some(Inline::Space | Inline::SoftBreak) => {},
                    _ => return None,
                }
                at += 1;
            }
        }
        Some((*phrase, &inlines[at..]))
    })
}

/// Whether a label is a decimal number of a clause, such as `2.1` or
/// `2.1.`.
fn is_decimal(label: &str) -> bool {
    let label = label.strip_suffix('.').unwrap_or(label);
    let Some((whole, fraction)) = label.split_once('.') else {
        return false;
    };
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    digits(whole) && digits(fraction)
}

/// Whether a label is the letter of a recital, such as `A.`.
fn is_letter(label: &str) -> bool {
    matches!(label.as_bytes(), [letter, b'.'] if letter.is_ascii_uppercase())
}

/// Typesets the title, with "of" and a company's name on lines of their own.
fn title(content: &[Inline]) -> Block {
    let text = stringify(content);
    let mut lines = vec![typst(content)];
    if !content.contains(&Inline::LineBreak)
        && let Some(at) = text.rfind(" of ").filter(|&at| at > 0)
    {
        let (head, name) = (&text[..at], &text[at + 4..]);
        let names_company = COMPANY_ENDINGS.iter().any(|ending| {
            name.strip_suffix(ending).is_some_and(|before| {
                !before
                    .bytes()
                    .last()
                    .is_some_and(|b| b.is_ascii_alphanumeric())
            })
        });
        if names_company {
            let str = |text: &str| typst(&[Inline::Str(text.into())]);
            lines = vec![str(head), "of".into(), str(name)];
            // A long title also breaks before its last "of the".
            if let Some(at) = head.rfind(" of the ").filter(|&at| at > 0)
                && head.len() > 48
            {
                lines = vec![
                    str(&head[..at]),
                    str(&head[at + 1..]),
                    "of".into(),
                    str(name),
                ];
            }
        }
    }
    raw(format!("#title([{}])", lines.join("], [")))
}

/// Splits a heading such as "Exhibit A: Form of Agreement" into its label
/// and the rest, as `text:match('^(Exhibit%s+%w+)%s*[:.]?%s*(.*)$')`.
fn labeled<'a>(text: &'a str, kind: &str) -> Option<(&'a str, &'a str)> {
    let rest = text.strip_prefix(kind)?;
    let after_space = rest.trim_start_matches(is_lua_space);
    if after_space.len() == rest.len() {
        return None;
    }
    let word = after_space
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(after_space.len());
    if word == 0 {
        return None;
    }
    let label_end = text.len() - after_space.len() + word;
    let rest = text[label_end..].trim_start_matches(is_lua_space);
    let rest = rest.strip_prefix([':', '.']).unwrap_or(rest);
    Some((&text[..label_end], rest.trim_start_matches(is_lua_space)))
}

/// Whether raw HTML is a page break, `<!-- pagebreak -->`.
fn is_pagebreak(html: &str) -> bool {
    let Some(rest) = html.strip_prefix("<!--") else {
        return false;
    };
    let rest = rest.trim_start_matches(is_lua_space);
    let Some(rest) = rest.strip_prefix("pagebreak") else {
        return false;
    };
    rest.trim_start_matches(is_lua_space).starts_with("-->")
}

/// Typesets a table. One whose header row is empty has no header. The
/// column with the longest text takes up the width that the others leave.
fn table_of(table: &Table) -> Block {
    let aligns: Vec<&str> = table
        .aligns
        .iter()
        .map(|align| match align {
            Align::Right => "right",
            Align::Center => "center",
            Align::Left | Align::Default => "left",
        })
        .collect();
    let mut widths = vec![0; aligns.len()];
    let mut cell_of = |cell: &[Block], column: usize| {
        widths[column] = widths[column].max(stringify_blocks(cell).len());
        format!("[{}]", typst_blocks(cell))
    };
    let mut header = Vec::new();
    let mut has_header = false;
    for (column, cell) in table.head.iter().enumerate() {
        if !stringify_blocks(cell).is_empty() {
            has_header = true;
        }
        header.push(cell_of(cell, column));
    }
    let mut cells = Vec::new();
    for row in &table.rows {
        let rendered: Vec<String> = row
            .iter()
            .enumerate()
            .map(|(column, cell)| cell_of(cell, column))
            .collect();
        cells.push(format!("  {},", rendered.join(", ")));
    }
    let mut widest = 0;
    for (column, &width) in widths.iter().enumerate() {
        if width > widths[widest] {
            widest = column;
        }
    }
    let columns: Vec<&str> = (0..widths.len())
        .map(|column| if column == widest { "1fr" } else { "auto" })
        .collect();
    let header = if has_header {
        format!("({},)", header.join(", "))
    } else {
        "none".into()
    };
    raw(format!(
        "#record-table(\n  columns: ({},),\n  aligns: ({},),\n  header: {header},\n{}\n)",
        columns.join(", "),
        aligns.join(", "),
        cells.join("\n")
    ))
}

/// A function that replaces an inline element with others, or gives it
/// back to keep it.
type Replace<'a> = dyn FnMut(Inline) -> Result<Vec<Inline>, Inline> + 'a;

/// Applies a function to each list of inlines in the front matter, then in
/// the blocks, each after the lists inside it, as Pandoc walks a filter of
/// `Inlines`.
fn walk_lists(
    meta: &mut BTreeMap<String, Meta>,
    blocks: &mut [Block],
    f: &mut dyn FnMut(Vec<Inline>) -> Vec<Inline>,
) {
    for value in meta.values_mut() {
        walk_meta_lists(value, f);
    }
    for block in blocks {
        walk_block_lists(block, f);
    }
}

fn walk_meta_lists(meta: &mut Meta, f: &mut dyn FnMut(Vec<Inline>) -> Vec<Inline>) {
    match meta {
        Meta::Map(map) => map.values_mut().for_each(|value| walk_meta_lists(value, f)),
        Meta::List(list) => list.iter_mut().for_each(|value| walk_meta_lists(value, f)),
        Meta::Inlines(inlines) => walk_inline_lists(inlines, f),
        Meta::Blocks(blocks) => blocks
            .iter_mut()
            .for_each(|block| walk_block_lists(block, f)),
        Meta::String(_) | Meta::Bool(_) => {},
    }
}

fn walk_block_lists(block: &mut Block, f: &mut dyn FnMut(Vec<Inline>) -> Vec<Inline>) {
    match block {
        Block::Plain(inlines)
        | Block::Para(inlines)
        | Block::Header {
            content: inlines, ..
        } => walk_inline_lists(inlines, f),
        Block::BlockQuote(blocks) | Block::Div { blocks, .. } => blocks
            .iter_mut()
            .for_each(|block| walk_block_lists(block, f)),
        Block::BulletList(items) | Block::OrderedList { items, .. } => items
            .iter_mut()
            .flatten()
            .for_each(|block| walk_block_lists(block, f)),
        Block::Table(table) => table
            .head
            .iter_mut()
            .chain(table.rows.iter_mut().flatten())
            .flatten()
            .for_each(|block| walk_block_lists(block, f)),
        Block::CodeBlock { .. } | Block::Raw(..) | Block::HorizontalRule => {},
    }
}

fn walk_inline_lists(inlines: &mut Vec<Inline>, f: &mut dyn FnMut(Vec<Inline>) -> Vec<Inline>) {
    for inline in inlines.iter_mut() {
        match inline {
            Inline::Emph(content)
            | Inline::Strong(content)
            | Inline::Strikeout(content)
            | Inline::Quoted(_, content)
            | Inline::Span(_, content)
            | Inline::Link { content, .. }
            | Inline::Image { alt: content, .. } => walk_inline_lists(content, f),
            Inline::Note(blocks) => blocks
                .iter_mut()
                .for_each(|block| walk_block_lists(block, f)),
            _ => {},
        }
    }
    *inlines = f(std::mem::take(inlines));
}

/// Applies a function to each inline element in the front matter, then in
/// the blocks, each after the elements inside it, as Pandoc walks a filter
/// of an element such as `Span`.
fn walk_elements(meta: &mut BTreeMap<String, Meta>, blocks: &mut [Block], f: &mut Replace) {
    for value in meta.values_mut() {
        walk_meta_elements(value, f);
    }
    for block in blocks {
        walk_block_elements(block, f);
    }
}

/// Applies a function to each inline element, as [`walk_elements`] does,
/// of the top-level blocks.
fn walk_tops(meta: &mut BTreeMap<String, Meta>, tops: &mut [Top], f: &mut Replace) {
    for value in meta.values_mut() {
        walk_meta_elements(value, f);
    }
    for top in tops {
        if let Top::Block(block) = top {
            walk_block_elements(block, f);
        }
    }
}

fn walk_meta_elements(meta: &mut Meta, f: &mut Replace) {
    match meta {
        Meta::Map(map) => map
            .values_mut()
            .for_each(|value| walk_meta_elements(value, f)),
        Meta::List(list) => list
            .iter_mut()
            .for_each(|value| walk_meta_elements(value, f)),
        Meta::Inlines(inlines) => walk_inline_elements(inlines, f),
        Meta::Blocks(blocks) => blocks
            .iter_mut()
            .for_each(|block| walk_block_elements(block, f)),
        Meta::String(_) | Meta::Bool(_) => {},
    }
}

fn walk_block_elements(block: &mut Block, f: &mut Replace) {
    match block {
        Block::Plain(inlines)
        | Block::Para(inlines)
        | Block::Header {
            content: inlines, ..
        } => walk_inline_elements(inlines, f),
        Block::BlockQuote(blocks) | Block::Div { blocks, .. } => blocks
            .iter_mut()
            .for_each(|block| walk_block_elements(block, f)),
        Block::BulletList(items) | Block::OrderedList { items, .. } => items
            .iter_mut()
            .flatten()
            .for_each(|block| walk_block_elements(block, f)),
        Block::Table(table) => table
            .head
            .iter_mut()
            .chain(table.rows.iter_mut().flatten())
            .flatten()
            .for_each(|block| walk_block_elements(block, f)),
        Block::CodeBlock { .. } | Block::Raw(..) | Block::HorizontalRule => {},
    }
}

fn walk_inline_elements(inlines: &mut Vec<Inline>, f: &mut Replace) {
    let mut out = Vec::with_capacity(inlines.len());
    for mut inline in std::mem::take(inlines) {
        match &mut inline {
            Inline::Emph(content)
            | Inline::Strong(content)
            | Inline::Strikeout(content)
            | Inline::Quoted(_, content)
            | Inline::Span(_, content)
            | Inline::Link { content, .. }
            | Inline::Image { alt: content, .. } => walk_inline_elements(content, f),
            Inline::Note(blocks) => blocks
                .iter_mut()
                .for_each(|block| walk_block_elements(block, f)),
            _ => {},
        }
        match f(inline) {
            Ok(replacement) => out.extend(replacement),
            Err(inline) => out.push(inline),
        }
    }
    *inlines = out;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapses_spaces_as_lua_does() {
        assert_eq!(collapse("a  b\tc"), "a b c");
        assert_eq!(collapse(" a "), " a ");
        assert_eq!(collapse("  a\n\nb  "), " a b ");
        assert_eq!(collapse(""), "");
    }

    #[test]
    fn splits_markers() {
        assert_eq!(split_marker("a{{ date }}b"), Some(("a", "date", "b")));
        assert_eq!(split_marker("{{a b}} {{c}}"), Some(("{{a b}} ", "c", "")));
        assert_eq!(split_marker("{{date"), None);
        assert!(has_marker("x{{a{b}}"));
        assert!(!has_marker("x{{a}b}}"));
    }

    #[test]
    fn labels_sections() {
        assert_eq!(
            labeled("Exhibit A: Form", "Exhibit"),
            Some(("Exhibit A", "Form"))
        );
        assert_eq!(
            labeled("Exhibit 1.2 Foo", "Exhibit"),
            Some(("Exhibit 1", "2 Foo"))
        );
        assert_eq!(labeled("Exhibit A", "Exhibit"), Some(("Exhibit A", "")));
        assert_eq!(labeled("Exhibits A", "Exhibit"), None);
        assert_eq!(labeled("Exhibit :", "Exhibit"), None);
    }

    #[test]
    fn tells_clauses() {
        let mut filter = Filter::default();
        let clause = |filter: &mut Filter, label: &str| {
            filter.clause_of(&[
                Inline::Str(label.into()),
                Inline::Space,
                Inline::Str("x".into()),
            ])
        };
        assert_eq!(clause(&mut filter, "2.1"), Some((1, "2.1".into())));
        assert_eq!(clause(&mut filter, "A."), Some((1, "A.".into())));
        assert_eq!(clause(&mut filter, "(1)"), Some((2, "(1)".into())));
        assert_eq!(clause(&mut filter, "(ii)"), Some((3, "(ii)".into())));
        assert_eq!(clause(&mut filter, "(h)"), Some((2, "(h)".into())));
        assert_eq!(clause(&mut filter, "(i)"), Some((2, "(i)".into())));
        assert_eq!(clause(&mut filter, "(i)"), Some((3, "(i)".into())));
        assert_eq!(clause(&mut filter, "2"), None);
    }
}
