// This is free and unencumbered software released into the public domain.

//! Reads Markdown with comrak into the elements that Pandoc reads it into,
//! as GitHub-flavored Markdown with smart punctuation (`gfm+smart`).
//!
//! comrak reads the Markdown without smart punctuation, and this module
//! puts it in as Pandoc's reader (commonmark-hs) does: a pair of quotes is
//! a quotation, an unpaired one is an apostrophe or an opening quote, and
//! hyphens and dots are dashes and ellipses.

use super::ast::{Align, Block, Format, Inline, Quote, Table, stringify};
use comrak::{
    Arena, Options,
    nodes::{AlertType, AstNode, ListDelimType, ListType, NodeValue, TableAlignment},
};
use std::collections::{HashMap, HashSet};

/// Reads Markdown, without its front matter, into blocks.
pub(crate) fn read(text: &str) -> Vec<Block> {
    let text = with_pandoc_tables(text);
    let arena = Arena::new();
    let root = comrak::parse_document(&arena, &text, &options());
    let mut reader = Reader::default();
    for node in root.descendants() {
        if let NodeValue::FootnoteDefinition(definition) = &node.data.borrow().value {
            reader.notes.insert(definition.name.clone(), node);
        }
    }
    reader.blocks(root)
}

/// The extensions of GitHub-flavored Markdown that Pandoc reads, but for
/// its emoji and math. comrak reads `~text~` as a subscript, which this
/// module turns back into text, as Pandoc has it; otherwise comrak would
/// read it as struck out.
fn options() -> Options<'static> {
    let mut options = Options::default();
    options.extension.strikethrough = true;
    options.extension.subscript = true;
    options.extension.table = true;
    options.extension.autolink = true;
    options.extension.tasklist = true;
    options.extension.footnotes = true;
    options.extension.alerts = true;
    options.parse.escaped_char_spans = true;
    options
}

/// Returns Markdown changed so that comrak finds the tables in it that
/// Pandoc finds. Pandoc reads lines after a line of text as text, rather
/// than as a table, and ends a table at a line without a pipe, rather than
/// read the line as a row. So a table right after text loses its delimiter
/// row to an escaped pipe, and a line without a pipe after a top-level table
/// begins a paragraph.
fn with_pandoc_tables(text: &str) -> String {
    let mut text = text.to_string();
    if !text.contains('|') {
        return text;
    }
    // Each change is to a table that comrak reads where Pandoc doesn't, and
    // the text is read again, since a change can make one:
    for _ in 0..text.len() {
        let arena = Arena::new();
        let root = comrak::parse_document(&arena, &text, &options());
        let starts: Vec<usize> = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(at, _)| at + 1))
            .collect();
        let line = |number: usize| {
            let start = starts[number - 1];
            let end = starts.get(number).map_or(text.len(), |end| end - 1);
            (start, &text[start..end])
        };
        let change = root.descendants().find_map(|node| {
            if !matches!(node.data.borrow().value, NodeValue::Table(_)) {
                return None;
            }
            let start = node.data.borrow().sourcepos.start.line;
            if let Some(previous) = node.previous_sibling()
                && matches!(previous.data.borrow().value, NodeValue::Paragraph)
                && previous.data.borrow().sourcepos.end.line + 1 == start
            {
                let (offset, delimiters) = line(start + 1);
                return delimiters.find('|').map(|at| (offset + at, "\\"));
            }
            if node.parent()?.parent().is_some() {
                return None;
            }
            node.children().skip(1).find_map(|row| {
                let (offset, text) = line(row.data.borrow().sourcepos.start.line);
                (!has_pipe(text)).then_some((offset, "\n"))
            })
        });
        let Some((offset, insert)) = change else {
            break;
        };
        text.insert_str(offset, insert);
    }
    text
}

/// Whether a line has a pipe that isn't escaped.
fn has_pipe(line: &str) -> bool {
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            },
            '|' => return true,
            _ => {},
        }
    }
    false
}

#[derive(Default)]
struct Reader<'a> {
    /// The footnotes, by name.
    notes: HashMap<String, &'a AstNode<'a>>,
    /// The identifiers of the headings so far.
    ids: HashSet<String>,
}

impl<'a> Reader<'a> {
    fn blocks(&mut self, node: &'a AstNode<'a>) -> Vec<Block> {
        node.children()
            .filter_map(|child| self.block(child))
            .collect()
    }

    fn block(&mut self, node: &'a AstNode<'a>) -> Option<Block> {
        let value = node.data.borrow().value.clone();
        Some(match value {
            NodeValue::Paragraph => Block::Para(self.inlines(node, Edge::LineEnd, Edge::LineEnd)),
            NodeValue::Heading(heading) => {
                let content = self.inlines(node, Edge::LineEnd, Edge::LineEnd);
                let id = self.identifier(&content);
                Block::Header {
                    level: heading.level.into(),
                    id,
                    content,
                }
            },
            NodeValue::CodeBlock(code) => {
                let class = code.info.split_whitespace().next().map(String::from);
                let code = code.literal.strip_suffix('\n').unwrap_or(&code.literal);
                Block::CodeBlock {
                    class,
                    code: code.into(),
                }
            },
            NodeValue::HtmlBlock(html) => Block::Raw(Format::Html, html.literal),
            NodeValue::BlockQuote => Block::BlockQuote(self.blocks(node)),
            NodeValue::List(list) => {
                let items = node
                    .children()
                    .map(|item| self.item(item, list.tight))
                    .collect();
                match list.list_type {
                    ListType::Bullet => Block::BulletList(items),
                    ListType::Ordered => Block::OrderedList {
                        start: list.start,
                        paren: list.delimiter == ListDelimType::Paren,
                        items,
                    },
                }
            },
            NodeValue::ThematicBreak(_) => Block::HorizontalRule,
            NodeValue::Table(table) => {
                let columns = table.num_columns;
                let aligns = table
                    .alignments
                    .iter()
                    .map(|align| match align {
                        TableAlignment::None => Align::Default,
                        TableAlignment::Left => Align::Left,
                        TableAlignment::Center => Align::Center,
                        TableAlignment::Right => Align::Right,
                    })
                    .collect();
                let mut rows: Vec<Vec<Vec<Block>>> = node
                    .children()
                    .map(|row| {
                        let mut cells: Vec<Vec<Block>> = row
                            .children()
                            .map(|cell| {
                                let inlines = self.inlines(cell, Edge::LineEnd, Edge::LineEnd);
                                if inlines.is_empty() {
                                    vec![]
                                } else {
                                    vec![Block::Plain(inlines)]
                                }
                            })
                            .collect();
                        cells.resize(columns, vec![]);
                        cells
                    })
                    .collect();
                let head = if rows.is_empty() {
                    vec![vec![]; columns]
                } else {
                    rows.remove(0)
                };
                Block::Table(Table { aligns, head, rows })
            },
            NodeValue::Alert(alert) => {
                let (class, title) = match alert.alert_type {
                    AlertType::Note => ("note", "Note"),
                    AlertType::Tip => ("tip", "Tip"),
                    AlertType::Important => ("important", "Important"),
                    AlertType::Warning => ("warning", "Warning"),
                    _ => ("caution", "Caution"),
                };
                let mut blocks = vec![Block::Div {
                    class: "title".into(),
                    blocks: vec![Block::Para(vec![Inline::Str(title.into())])],
                }];
                blocks.extend(self.blocks(node));
                Block::Div {
                    class: class.into(),
                    blocks,
                }
            },
            // A footnote is read where it's referred to.
            _ => return None,
        })
    }

    /// Reads an item of a list, whose paragraphs are plain if the list is
    /// tight, with the box of a task item before its text.
    fn item(&mut self, node: &'a AstNode<'a>, tight: bool) -> Vec<Block> {
        let mut blocks = self.blocks(node);
        if tight {
            for block in &mut blocks {
                if let Block::Para(inlines) = block {
                    *block = Block::Plain(std::mem::take(inlines));
                }
            }
        }
        if let NodeValue::TaskItem(task) = &node.data.borrow().value
            && let Some(Block::Plain(inlines) | Block::Para(inlines)) = blocks.first_mut()
        {
            let checkbox = if task.symbol.is_some() { "☒" } else { "☐" };
            inlines.splice(0..0, [Inline::Str(checkbox.into()), Inline::Space]);
        }
        blocks
    }

    /// Returns the identifier of a heading, as GitHub makes it from its
    /// text, and as Pandoc makes it unique.
    fn identifier(&mut self, content: &[Inline]) -> String {
        let mut base: String = stringify(content)
            .to_lowercase()
            .chars()
            .filter_map(|c| match c {
                c if c.is_whitespace() => Some('-'),
                c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
                _ => None,
            })
            .collect();
        if base.is_empty() {
            base = "section".into();
        }
        let mut id = base.clone();
        let mut number = 0;
        while self.ids.contains(&id) {
            number += 1;
            id = format!("{base}-{number}");
        }
        self.ids.insert(id.clone());
        id
    }

    /// Reads the inline children of a node. `start` and `end` are what's
    /// just outside them, as a quote's neighbors.
    fn inlines(&mut self, node: &'a AstNode<'a>, start: Edge, end: Edge) -> Vec<Inline> {
        let mut atoms = Vec::new();
        self.atoms(node, &mut atoms);
        let chunks = chunks(atoms, start, end);
        let mut inlines = Vec::new();
        for chunk in process_quotes(chunks) {
            chunk.push_to(&mut inlines);
        }
        inlines
    }

    fn atoms(&mut self, node: &'a AstNode<'a>, atoms: &mut Vec<Atom>) {
        for child in node.children() {
            let value = child.data.borrow().value.clone();
            let symbols = |left, right| (Edge::Symbol(left), Edge::Symbol(right));
            let (inline, (left, right), bracket) = match value {
                NodeValue::Text(text) => {
                    match atoms.last_mut() {
                        Some(Atom::Text(last)) => last.push_str(&text),
                        _ => atoms.push(Atom::Text(text.into_owned())),
                    }
                    continue;
                },
                NodeValue::Escaped => {
                    let text: String = child
                        .children()
                        .filter_map(|text| text.data.borrow().value.text().map(String::from))
                        .collect();
                    atoms.push(Atom::Literal(text));
                    continue;
                },
                NodeValue::SoftBreak => {
                    atoms.push(Atom::Break(Inline::SoftBreak));
                    continue;
                },
                NodeValue::LineBreak => {
                    atoms.push(Atom::Break(Inline::LineBreak));
                    continue;
                },
                // `~text~` is text, in Pandoc's GFM:
                NodeValue::Subscript => {
                    atoms.push(Atom::Text("~".into()));
                    self.atoms(child, atoms);
                    match atoms.last_mut() {
                        Some(Atom::Text(last)) => last.push('~'),
                        _ => atoms.push(Atom::Text("~".into())),
                    }
                    continue;
                },
                NodeValue::Code(code) => (Inline::Code(code.literal), symbols('`', '`'), false),
                NodeValue::HtmlInline(html) => {
                    (Inline::Raw(Format::Html, html), symbols('<', '>'), false)
                },
                NodeValue::Emph(_) => {
                    let content = self.inlines(child, Edge::Symbol('*'), Edge::Symbol('*'));
                    (Inline::Emph(content), symbols('*', '*'), false)
                },
                NodeValue::Strong(_) => {
                    let content = self.inlines(child, Edge::Symbol('*'), Edge::Symbol('*'));
                    (Inline::Strong(content), symbols('*', '*'), false)
                },
                NodeValue::Strikethrough(_) => {
                    let content = self.inlines(child, Edge::Symbol('~'), Edge::Symbol('~'));
                    (Inline::Strikeout(content), symbols('~', '~'), false)
                },
                NodeValue::Link(link) => match autolink_text(child, &link.url) {
                    // An autolink is its text, without smart punctuation:
                    Some(text) => {
                        let edges = (
                            text.chars().next().map_or(Edge::Word, Edge::of),
                            text.chars().last().map_or(Edge::Word, Edge::of),
                        );
                        let link = Inline::Link {
                            content: vec![Inline::Str(text)],
                            url: link.url,
                            title: link.title,
                        };
                        (link, edges, false)
                    },
                    None => {
                        let content = self.inlines(child, Edge::Symbol('['), Edge::Symbol(']'));
                        let link = Inline::Link {
                            content,
                            url: link.url,
                            title: link.title,
                        };
                        (link, symbols('[', ')'), true)
                    },
                },
                NodeValue::Image(link) => {
                    let alt = self.inlines(child, Edge::Symbol('['), Edge::Symbol(']'));
                    let image = Inline::Image {
                        alt,
                        url: link.url,
                        title: link.title,
                    };
                    (image, symbols('!', ')'), true)
                },
                NodeValue::FootnoteReference(reference) => match self.notes.get(&reference.name) {
                    Some(&definition) => {
                        let note = Inline::Note(self.blocks(definition));
                        (note, symbols('[', ']'), true)
                    },
                    None => {
                        atoms.push(Atom::Literal(format!("[^{}]", reference.name)));
                        continue;
                    },
                },
                _ => continue,
            };
            atoms.push(Atom::Node {
                inline,
                left,
                right,
                bracket,
            });
        }
    }
}

/// Returns the text of a link that comrak made of a URL or an email address
/// in the text, if it's one.
fn autolink_text<'a>(node: &'a AstNode<'a>, url: &str) -> Option<String> {
    let mut children = node.children();
    let (Some(child), None) = (children.next(), children.next()) else {
        return None;
    };
    let text = child.data.borrow().value.text()?.to_string();
    let is_autolink = url == text
        || url.strip_prefix("mailto:") == Some(text.as_str())
        || url.strip_prefix("http://") == Some(text.as_str());
    is_autolink.then_some(text)
}

/// What is next to a quote, of the kinds that commonmark-hs tells apart to
/// tell whether the quote opens or closes a quotation.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Edge {
    Space,
    LineEnd,
    Word,
    Symbol(char),
}

impl Edge {
    fn of(c: char) -> Self {
        match c {
            ' ' | '\t' => Self::Space,
            '\n' | '\r' => Self::LineEnd,
            c if c.is_ascii_alphanumeric() || (!c.is_ascii() && c.is_alphanumeric()) => Self::Word,
            c if c.is_whitespace() => Self::Space,
            c => Self::Symbol(c),
        }
    }

    fn is_space(self) -> bool {
        matches!(self, Self::Space | Self::LineEnd)
    }

    fn is_symbol(self) -> bool {
        matches!(self, Self::Symbol(_))
    }
}

/// A piece of inline content as comrak reads it.
#[derive(Debug)]
enum Atom {
    /// Text, to put smart punctuation in.
    Text(String),
    /// Text as it's written, such as an escaped character.
    Literal(String),
    Break(Inline),
    /// Another inline element, with what's at its ends, and whether it
    /// ends in a bracket that closes another, as a link does.
    Node {
        inline: Inline,
        left: Edge,
        right: Edge,
        bracket: bool,
    },
}

impl Atom {
    fn left(&self) -> Edge {
        match self {
            Self::Text(text) => text.chars().next().map_or(Edge::LineEnd, Edge::of),
            Self::Literal(_) => Edge::Symbol('\\'),
            Self::Break(_) => Edge::LineEnd,
            Self::Node { left, .. } => *left,
        }
    }

    fn right(&self) -> Edge {
        match self {
            Self::Text(text) | Self::Literal(text) => {
                text.chars().last().map_or(Edge::LineEnd, Edge::of)
            },
            Self::Break(_) => Edge::LineEnd,
            Self::Node { right, .. } => *right,
        }
    }
}

/// A piece of inline content, as commonmark-hs pairs quotes in it.
#[derive(Debug)]
struct Chunk {
    /// Where it is, in order.
    pos: usize,
    kind: Kind,
}

#[derive(Debug)]
enum Kind {
    /// A run of quotes of one kind.
    Delim {
        quote: char,
        count: usize,
        can_open: bool,
        can_close: bool,
    },
    Text(String),
    Inline(Inline),
    Quoted(Quote, Vec<Chunk>),
}

impl Chunk {
    /// Adds the chunk to inlines, as Pandoc's builder does, which joins
    /// text and spaces.
    fn push_to(self, inlines: &mut Vec<Inline>) {
        match self.kind {
            Kind::Delim { quote, count, .. } => {
                // An unpaired quote is an apostrophe, or an opening double
                // quote:
                let fallback = if quote == '\'' { '’' } else { '“' };
                push(inlines, Inline::Str(fallback.to_string().repeat(count)));
            },
            Kind::Text(text) => {
                let mut word = String::new();
                for c in text.chars() {
                    if matches!(c, ' ' | '\t' | '\n' | '\r') {
                        if !word.is_empty() {
                            push(inlines, Inline::Str(std::mem::take(&mut word)));
                        }
                        push(inlines, Inline::Space);
                    } else {
                        word.push(c);
                    }
                }
                if !word.is_empty() {
                    push(inlines, Inline::Str(word));
                }
            },
            Kind::Inline(inline) => push(inlines, inline),
            Kind::Quoted(quote, chunks) => {
                let mut content = Vec::new();
                for chunk in chunks {
                    chunk.push_to(&mut content);
                }
                push(inlines, Inline::Quoted(quote, content));
            },
        }
    }
}

/// Adds an inline element to others, as Pandoc's builder does: joining
/// text to text, and a space to a line break.
pub(crate) fn push(inlines: &mut Vec<Inline>, inline: Inline) {
    use Inline::*;
    let Some(last) = inlines.last_mut() else {
        inlines.push(inline);
        return;
    };
    match (last, inline) {
        (Space, Space) | (SoftBreak, Space) | (SoftBreak, SoftBreak) | (LineBreak, Space) => {},
        (last @ Space, SoftBreak) => *last = SoftBreak,
        (last @ (Space | SoftBreak), LineBreak) => *last = LineBreak,
        (LineBreak, SoftBreak) => {},
        (Str(last), Str(text)) => last.push_str(&text),
        (Emph(last), Emph(content))
        | (Strong(last), Strong(content))
        | (Strikeout(last), Strikeout(content)) => last.extend(content),
        (_, inline) => inlines.push(inline),
    }
}

/// Turns atoms into chunks: text, with dashes and ellipses in it, and runs
/// of quotes, which can open or close a quotation by what's next to them.
fn chunks(atoms: Vec<Atom>, start: Edge, end: Edge) -> Vec<Chunk> {
    let edges: Vec<(Edge, Edge)> = (0..atoms.len())
        .map(|index| {
            let before = index
                .checked_sub(1)
                .map_or(start, |index| atoms[index].right());
            let after = atoms.get(index + 1).map_or(end, Atom::left);
            (before, after)
        })
        .collect();
    let brackets: Vec<bool> = (0..atoms.len())
        .map(|index| {
            index
                .checked_sub(1)
                .is_some_and(|index| matches!(atoms[index], Atom::Node { bracket: true, .. }))
        })
        .collect();
    let mut chunks = Vec::new();
    let mut add = |kind| {
        let pos = chunks.len();
        chunks.push(Chunk { pos, kind });
    };
    for (index, atom) in atoms.into_iter().enumerate() {
        let (before, after) = edges[index];
        match atom {
            Atom::Text(text) => {
                let chars: Vec<char> = text.chars().collect();
                let mut buffer = String::new();
                let mut at = 0;
                while at < chars.len() {
                    let c = chars[at];
                    match c {
                        '-' => {
                            let run = chars[at..].iter().take_while(|&&c| c == '-').count();
                            buffer.push_str(&dashes(run));
                            at += run;
                        },
                        '.' if chars[at..].starts_with(&['.', '.', '.']) => {
                            buffer.push('…');
                            at += 3;
                        },
                        '\'' | '"' => {
                            let run = chars[at..].iter().take_while(|&&q| q == c).count();
                            let previous =
                                at.checked_sub(1).map_or(before, |at| Edge::of(chars[at]));
                            let next = chars.get(at + run).map_or(after, |&c| Edge::of(c));
                            let (mut can_open, can_close) = flanking(previous, next);
                            // A single quote can't open after a bracket that
                            // closes another, as in `[a]'s`:
                            if c == '\''
                                && (previous == Edge::Symbol(']') || (at == 0 && brackets[index]))
                            {
                                can_open = false;
                            }
                            if !buffer.is_empty() {
                                add(Kind::Text(std::mem::take(&mut buffer)));
                            }
                            add(Kind::Delim {
                                quote: c,
                                count: run,
                                can_open,
                                can_close,
                            });
                            at += run;
                        },
                        c => {
                            buffer.push(c);
                            at += 1;
                        },
                    }
                }
                if !buffer.is_empty() {
                    add(Kind::Text(buffer));
                }
            },
            Atom::Literal(text) => add(Kind::Text(text)),
            Atom::Break(inline) | Atom::Node { inline, .. } => add(Kind::Inline(inline)),
        }
    }
    chunks
}

/// Returns a run of hyphens as dashes, as commonmark-hs does: three to an
/// em dash and two to an en dash, with as many em dashes as can be.
fn dashes(count: usize) -> String {
    let (em, en) = match count {
        1 => return "-".into(),
        n if n % 3 == 0 => (n / 3, 0),
        n if n % 2 == 0 => (0, n / 2),
        n if n % 3 == 2 => ((n - 2) / 3, 1),
        n => ((n - 4) / 3, 2),
    };
    "—".repeat(em) + &"–".repeat(en)
}

/// Returns whether a run of quotes between these neighbors can open and
/// close a quotation, as commonmark-hs tells for a delimiter that can't be
/// inside a word.
fn flanking(previous: Edge, next: Edge) -> (bool, bool) {
    let preceded_by_space = previous.is_space();
    let preceded_by_symbol = previous.is_symbol();
    let followed_by_space = next.is_space();
    let followed_by_symbol = !followed_by_space && next != Edge::Word;
    let left =
        !followed_by_space && (!followed_by_symbol || preceded_by_space || preceded_by_symbol);
    let right =
        !preceded_by_space && (!preceded_by_symbol || followed_by_space || followed_by_symbol);
    let can_open = left && (!right || preceded_by_symbol);
    let can_close = right && (!left || followed_by_symbol);
    (can_open, can_close)
}

/// Pairs the quotes in chunks, as commonmark-hs pairs delimiters
/// (`processEm`): each closing quote with the nearest opening one before
/// it that it can pair with.
fn process_quotes(mut chunks: Vec<Chunk>) -> Vec<Chunk> {
    let Some(start) = chunks
        .iter()
        .position(|chunk| matches!(chunk.kind, Kind::Delim { can_open: true, .. }))
    else {
        return chunks;
    };
    let mut left = Some(start);
    let mut right = start;
    let mut bottoms: HashMap<(char, bool, usize), usize> = HashMap::new();
    while right < chunks.len() {
        let Kind::Delim {
            quote,
            count,
            can_open,
            can_close: true,
        } = chunks[right].kind
        else {
            left = Some(left.map_or(right, |left| left + 1));
            right += 1;
            continue;
        };
        let key = (quote, can_open, count % 3);
        let Some(at) = left else {
            bottoms.insert(key, chunks[right].pos);
            left = Some(right);
            right += 1;
            continue;
        };
        if at != right && pairs(&chunks[at].kind, &chunks[right].kind) {
            let Kind::Delim { count: opening, .. } = chunks[at].kind else {
                unreachable!()
            };
            let contents: Vec<Chunk> = chunks.drain(at + 1..right).collect();
            let pos = chunks[at].pos;
            let quoted = Chunk {
                pos,
                kind: Kind::Quoted(
                    if quote == '\'' {
                        Quote::Single
                    } else {
                        Quote::Double
                    },
                    contents,
                ),
            };
            let mut replacement = Vec::new();
            let mut closer = chunks.remove(at + 1);
            let mut opener = chunks.remove(at);
            if opening > 1 {
                if let Kind::Delim { count, .. } = &mut opener.kind {
                    *count -= 1;
                }
                replacement.push(opener);
            }
            let index = at + replacement.len();
            replacement.push(quoted);
            if count > 1 {
                if let Kind::Delim { count, .. } = &mut closer.kind {
                    *count -= 1;
                }
                replacement.push(closer);
            }
            chunks.splice(at..at, replacement);
            left = Some(index);
            right = index + 1;
        } else if bottoms
            .get(&key)
            .is_some_and(|&bottom| chunks[at].pos <= bottom)
        {
            bottoms.insert(key, chunks[right].pos);
            left = Some(right);
            right += 1;
        } else {
            left = at.checked_sub(1);
        }
    }
    chunks
}

/// Returns whether an opening and a closing run of quotes pair, as
/// commonmark-hs tells (`delimsMatch`).
fn pairs(opener: &Kind, closer: &Kind) -> bool {
    let (
        Kind::Delim {
            quote: open_quote,
            count: open_count,
            can_open: open_opens,
            can_close: open_closes,
        },
        Kind::Delim {
            quote: close_quote,
            count: close_count,
            can_open: close_opens,
            can_close: close_closes,
        },
    ) = (opener, closer)
    else {
        return false;
    };
    *open_opens
        && *close_closes
        && open_quote == close_quote
        && (!((*open_opens && *open_closes) || (*close_opens && *close_closes))
            || close_count % 3 == 0
            || (open_count + close_count) % 3 != 0)
}
