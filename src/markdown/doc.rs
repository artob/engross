// This is free and unencumbered software released into the public domain.

//! A document of lines laid out as Pandoc's doclayout lays it out, as much
//! of it as the Typst writer uses, and with no width to wrap lines at: the
//! writer joins pieces of markup into one, and the layout decides where
//! their lines break and how far each one is indented.

use std::ops::Add;

/// A piece of a document, as doclayout has it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Doc {
    Empty,
    /// Text without line breaks.
    Text(String),
    /// A space, unless at the start of a line.
    Space,
    /// Text only at the start of a line.
    AfterBreak(String),
    /// A line break, unless at the start of a line.
    Cr,
    /// A line break.
    NewLine,
    /// As many line breaks as make so many blank lines, unless there are as
    /// many.
    BlankLines(usize),
    /// A document with each of its lines but the first after text, such as
    /// an indent.
    Prefixed(String, Box<Doc>),
    Concat(Box<Doc>, Box<Doc>),
}

impl Add for Doc {
    type Output = Doc;

    /// Puts one document after another, on the same line.
    fn add(self, other: Doc) -> Doc {
        match (self, other) {
            (doc, Doc::Empty) | (Doc::Empty, doc) => doc,
            (first, second) => Doc::Concat(Box::new(first), Box::new(second)),
        }
    }
}

impl From<&str> for Doc {
    fn from(text: &str) -> Self {
        literal(text)
    }
}

/// Text, which may have line breaks.
pub(crate) fn literal(text: &str) -> Doc {
    let mut doc = Doc::Empty;
    for (index, line) in text.split('\n').enumerate() {
        if index > 0 {
            doc = doc + Doc::NewLine;
        }
        if !line.is_empty() {
            doc = doc + Doc::Text(line.into());
        }
    }
    doc
}

pub(crate) fn space() -> Doc {
    Doc::Space
}

pub(crate) fn cr() -> Doc {
    Doc::Cr
}

pub(crate) fn blankline() -> Doc {
    Doc::BlankLines(1)
}

impl Doc {
    pub(crate) fn is_empty(&self) -> bool {
        *self == Doc::Empty
    }

    /// Puts one document above another (`$$`).
    pub(crate) fn above(self, other: Doc) -> Doc {
        if self.is_empty() {
            other
        } else if other.is_empty() {
            self
        } else {
            self + cr() + other
        }
    }

    /// Puts one document above another, with a blank line between them
    /// (`$+$`).
    fn above_blank(self, other: Doc) -> Doc {
        if self.is_empty() {
            other
        } else if other.is_empty() {
            self
        } else {
            self + blankline() + other
        }
    }

    /// Takes the line breaks and spaces off the end of a document.
    pub(crate) fn chomp(self) -> Doc {
        match self {
            Doc::BlankLines(_) | Doc::NewLine | Doc::Cr | Doc::Space => Doc::Empty,
            Doc::Prefixed(prefix, doc) => Doc::Prefixed(prefix, Box::new(doc.chomp())),
            Doc::Concat(first, second) => match *first {
                Doc::Concat(x, y) => Doc::Concat(x, Box::new(*y + *second)).chomp(),
                first => match second.chomp() {
                    Doc::Empty => first.chomp(),
                    second => first + second,
                },
            },
            doc => doc,
        }
    }

    /// Makes the spaces of a document unbreakable, as text.
    pub(crate) fn nowrap(self) -> Doc {
        match self {
            Doc::Space => Doc::Text(" ".into()),
            Doc::Concat(first, second) => {
                Doc::Concat(Box::new(first.nowrap()), Box::new(second.nowrap()))
            },
            Doc::Prefixed(prefix, doc) => Doc::Prefixed(prefix, Box::new(doc.nowrap())),
            doc => doc,
        }
    }
}

/// Puts documents one above another.
pub(crate) fn vcat(docs: impl IntoIterator<Item = Doc>) -> Doc {
    let docs: Vec<Doc> = docs.into_iter().collect();
    docs.into_iter()
        .rev()
        .fold(Doc::Empty, |below, doc| doc.above(below))
}

/// Puts documents one above another, with blank lines between them.
pub(crate) fn vsep(docs: impl IntoIterator<Item = Doc>) -> Doc {
    let docs: Vec<Doc> = docs.into_iter().collect();
    docs.into_iter()
        .rev()
        .fold(Doc::Empty, |below, doc| doc.above_blank(below))
}

/// Puts documents one after another, on the same line.
pub(crate) fn hcat(docs: impl IntoIterator<Item = Doc>) -> Doc {
    let docs: Vec<Doc> = docs.into_iter().collect();
    docs.into_iter()
        .rev()
        .fold(Doc::Empty, |after, doc| doc + after)
}

/// Indents each line of a document but the first.
pub(crate) fn nest(indent: usize, doc: Doc) -> Doc {
    if doc.is_empty() {
        Doc::Empty
    } else {
        Doc::Prefixed(" ".repeat(indent), Box::new(doc))
    }
}

/// Puts a document after another, and indents its lines but the first.
pub(crate) fn hang(indent: usize, start: Doc, doc: Doc) -> Doc {
    start + nest(indent, doc)
}

pub(crate) fn brackets(doc: Doc) -> Doc {
    Doc::from("[") + doc + Doc::from("]")
}

pub(crate) fn parens(doc: Doc) -> Doc {
    Doc::from("(") + doc + Doc::from(")")
}

/// A document as a list of its pieces, as doclayout renders it.
#[derive(Clone, Debug, PartialEq)]
enum Flat {
    Text(String),
    Space,
    AfterBreak(Vec<Flat>),
    Cr,
    NewLine,
    BlankLines(usize),
    Prefixed(String, Vec<Flat>),
}

fn flatten(doc: Doc, flat: &mut Vec<Flat>) {
    match doc {
        Doc::Empty => {},
        Doc::Text(text) => flat.push(Flat::Text(text)),
        Doc::Space => flat.push(Flat::Space),
        Doc::AfterBreak(text) => {
            let mut inner = Vec::new();
            flatten(literal(&text), &mut inner);
            if !inner.is_empty() {
                flat.push(Flat::AfterBreak(inner));
            }
        },
        Doc::Cr => flat.push(Flat::Cr),
        Doc::NewLine => flat.push(Flat::NewLine),
        Doc::BlankLines(count) => flat.push(Flat::BlankLines(count)),
        Doc::Prefixed(prefix, doc) => {
            let mut inner = Vec::new();
            flatten(*doc, &mut inner);
            if !inner.is_empty() {
                flat.push(Flat::Prefixed(prefix, inner));
            }
        },
        Doc::Concat(first, second) => {
            flatten(*first, flat);
            flatten(*second, flat);
        },
    }
}

/// Joins the line breaks and spaces that follow one another, as doclayout
/// does, and takes those at the end for a line break.
fn normalize(flat: Vec<Flat>) -> Vec<Flat> {
    use Flat::*;
    let mut out: Vec<Flat> = Vec::with_capacity(flat.len());
    for next in flat {
        let joined = match (out.last(), &next) {
            (Some(BlankLines(m)), BlankLines(n)) => Some(BlankLines(*m.max(n))),
            (Some(BlankLines(m)), Space | Cr | NewLine) => Some(BlankLines(*m)),
            (Some(NewLine | Cr | Space), BlankLines(m)) => Some(BlankLines(*m)),
            (Some(NewLine), Space | Cr) => Some(NewLine),
            (Some(Cr), Cr | Space) | (Some(Space), Cr) => Some(Cr),
            (Some(Space), NewLine) => Some(NewLine),
            (Some(Space), Space) => Some(Space),
            _ => None,
        };
        match joined {
            Some(joined) => *out.last_mut().unwrap() = joined,
            None => out.push(next),
        }
    }
    match out.last() {
        Some(NewLine | BlankLines(_)) => *out.last_mut().unwrap() = Cr,
        Some(Space) => {
            out.pop();
        },
        _ => {},
    }
    out
}

/// Lays out a document as text.
pub(crate) fn render(doc: Doc) -> String {
    let mut flat = Vec::new();
    flatten(doc, &mut flat);
    let mut renderer = Renderer {
        output: String::new(),
        column: 0,
        newlines: 2,
        prefix: String::new(),
    };
    renderer.render(normalize(flat));
    renderer.output
}

struct Renderer {
    output: String,
    column: usize,
    /// How many line breaks precede, if nothing else has since.
    newlines: usize,
    prefix: String,
}

impl Renderer {
    fn render(&mut self, flat: Vec<Flat>) {
        let mut items = flat.into_iter().peekable();
        while let Some(item) = items.next() {
            match item {
                Flat::Text(text) => self.text(&text),
                Flat::Space => {
                    while items.next_if_eq(&Flat::Space).is_some() {}
                    if self.column > 0 {
                        self.text(" ");
                    }
                },
                Flat::AfterBreak(inner) => {
                    if self.newlines > 0 {
                        self.render(inner);
                    }
                },
                Flat::Cr => {
                    if self.newlines == 0 {
                        self.newline();
                    }
                },
                Flat::NewLine => self.newline(),
                Flat::BlankLines(count) => {
                    if self.newlines <= count {
                        for _ in 0..1 + count - self.newlines {
                            self.newline();
                        }
                    }
                },
                Flat::Prefixed(prefix, inner) => {
                    let outer = self.prefix.clone();
                    self.prefix.push_str(&prefix);
                    self.render(normalize(inner));
                    self.prefix = outer;
                },
            }
        }
    }

    fn text(&mut self, text: &str) {
        if self.column == 0 && !self.prefix.is_empty() {
            self.output.push_str(&self.prefix);
            self.column = self.prefix.chars().count();
        }
        self.output.push_str(text);
        self.column += text.chars().count();
        self.newlines = 0;
    }

    fn newline(&mut self) {
        if self.column == 0 && !self.prefix.is_empty() {
            self.output.push_str(self.prefix.trim_end());
        }
        self.output.push('\n');
        self.column = 0;
        self.newlines += 1;
    }
}
