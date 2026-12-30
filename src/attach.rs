// This is free and unencumbered software released into the public domain.

//! Attaches PDFs after a document's own pages, as its front matter asks:
//!
//! ```yaml
//! ---
//! attach:
//!   - file: ../agreements/agreement-signed.pdf
//!     pages: 1-11
//! ---
//! ```
//!
//! A path is relative to the draft's directory. `pages` is a range of
//! qpdf's, such as `1-11` or `2-z` (`z` is the last page), and is every
//! page if it's left out.

use crate::{Error, assets::Assets, qpdf};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
};

/// A PDF to attach, and which of its pages.
#[derive(Debug, PartialEq)]
pub(crate) struct Attachment {
    pub(crate) path: PathBuf,
    pub(crate) pages: String,
}

/// Returns the PDFs that the front matter of the Markdown file `input`
/// attaches.
pub(crate) fn attachments(input: &Path) -> Result<Vec<Attachment>, Error> {
    let text = fs::read_to_string(input).map_err(|source| Error::Read {
        path: input.into(),
        source,
    })?;
    let Some(front_matter) = front_matter(&text) else {
        return Ok(Vec::new());
    };
    let invalid = |message: String| Error::FrontMatter {
        path: input.into(),
        message,
    };
    let meta: Value = serde_saphyr::from_str(front_matter).map_err(|e| invalid(e.to_string()))?;
    let items = match meta.get("attach") {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(items)) => items.clone(),
        Some(item) => vec![item.clone()],
    };
    let directory = input.parent().unwrap_or(Path::new(""));
    let mut attachments = Vec::new();
    for item in items {
        let (file, pages) = match &item {
            Value::Object(item) => (item.get("file"), item.get("pages")),
            file => (Some(file), None),
        };
        let file = file.map(text_of).unwrap_or_default();
        let path = directory.join(&file);
        if file.is_empty() || !path.is_file() {
            return Err(Error::AttachmentNotFound {
                path: input.into(),
                file,
            });
        }
        let pages = match pages {
            None | Some(Value::Null) => "1-z".into(),
            Some(pages) => text_of(pages),
        };
        attachments.push(Attachment { path, pages });
    }
    Ok(attachments)
}

/// Returns a YAML value as text: a string as it is, and anything else as
/// JSON writes it, such as a number.
fn text_of(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        value => value.to_string(),
    }
}

/// Returns the YAML front matter at the head of a Markdown text, between a
/// line of `---` and a line of `---` or `...`, if it has one.
fn front_matter(text: &str) -> Option<&str> {
    let (first, rest) = text.split_once('\n')?;
    if first.trim_end_matches([' ', '\t']) != "---" {
        return None;
    }
    // The lines up to the first closing line, which is preceded by a line
    // break of its own (so the front matter may be empty only if it has an
    // empty line):
    let mut offset = 0;
    while let Some(end) = rest[offset..].find('\n') {
        let line_start = offset + end + 1;
        let line_end = rest[line_start..].find('\n')? + line_start;
        let line = rest[line_start..line_end].trim_end_matches([' ', '\t']);
        if line == "---" || line == "..." {
            return Some(&rest[..offset + end]);
        }
        offset = line_start;
    }
    None
}

/// Attaches the pages of `attachments` after those of the PDF file `pdf`,
/// with their white text removed (see [`strip_white_text`]). Returns how
/// many pages were attached.
pub(crate) fn attach(
    pdf: &Path,
    attachments: &[Attachment],
    assets: &Assets,
) -> Result<usize, Error> {
    let before = qpdf::pages(pdf)?;
    let mut copies = Vec::new();
    for (index, attachment) in attachments.iter().enumerate() {
        let copy = assets.dir().join(format!("attached-{}.pdf", index + 1));
        attachable(attachment, &copy)?;
        copies.push(copy);
    }
    let joined = assets.dir().join("joined.pdf");
    qpdf::join(pdf, &copies, &joined)?;
    fs::rename(&joined, pdf).map_err(Error::Temporary)?;
    Ok(qpdf::pages(pdf)?.saturating_sub(before))
}

/// Writes a copy of the pages of an attachment, to attach, as `copy`:
/// without the white text of the markers of the fields that were signed in
/// it, which would make fields again in the document that it's attached
/// to. qpdf writes the pages out plainly, to edit as text, and repairs them
/// after.
fn attachable(attachment: &Attachment, copy: &Path) -> Result<(), Error> {
    let plain = copy.with_extension("qdf");
    qpdf::qdf(&attachment.path, &attachment.pages, &plain)?;
    let text = fs::read(&plain).map_err(Error::Temporary)?;
    fs::write(&plain, strip_page_contents(&text)).map_err(Error::Temporary)?;
    let fixed = qpdf::fix_qdf(&plain)?;
    fs::write(&plain, fixed).map_err(Error::Temporary)?;
    qpdf::rewrite(&plain, copy)?;
    Ok(())
}

/// Returns a QDF file with the white text removed from the content stream
/// of each of its pages, which a comment `%% Contents for page N` precedes.
fn strip_page_contents(qdf: &[u8]) -> Vec<u8> {
    const HEADER: &[u8] = b"%% Contents for page ";
    let mut result = Vec::with_capacity(qdf.len());
    let mut pos = 0;
    while let Some(found) = find_header(qdf, pos, HEADER) {
        // The header line: the comment and the page number.
        let mut after = found + HEADER.len();
        let digits = qdf[after..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count();
        if digits == 0 || qdf.get(after + digits) != Some(&b'\n') {
            result.extend_from_slice(&qdf[pos..found + 1]);
            pos = found + 1;
            continue;
        }
        after += digits + 1;
        let Some(stream) = find(qdf, after, b"\nstream\n") else {
            break;
        };
        let content_start = stream + b"\nstream\n".len();
        let Some(content_end) = find(qdf, content_start, b"\nendstream\n") else {
            break;
        };
        result.extend_from_slice(&qdf[pos..content_start]);
        result.extend_from_slice(&strip_white_text(&qdf[content_start..content_end]).0);
        let tail_end = content_end + b"\nendstream\n".len();
        result.extend_from_slice(&qdf[content_end..tail_end]);
        pos = tail_end;
    }
    result.extend_from_slice(&qdf[pos..]);
    result
}

/// Returns where `header` next starts a line, at or after `from`.
fn find_header(text: &[u8], from: usize, header: &[u8]) -> Option<usize> {
    let mut at = from;
    while let Some(found) = find(text, at, header) {
        if found == 0 || text[found - 1] == b'\n' {
            return Some(found);
        }
        at = found + 1;
    }
    None
}

/// Returns where `needle` next occurs in `text`, at or after `from`.
fn find(text: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    text.get(from..)?
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|at| from + at)
}

/// Whether a byte is white space in a PDF content stream.
fn is_space(byte: u8) -> bool {
    matches!(byte, b'\0' | b'\t' | b'\n' | b'\x0c' | b'\r' | b' ')
}

/// Whether a byte ends a word (an operator or a number) in a content
/// stream.
fn is_delimiter(byte: u8) -> bool {
    is_space(byte) || b"()<>[]{}/%".contains(&byte)
}

/// Returns a page's content stream without the text that it shows in
/// white, and how many pieces of text that was. White text is how a
/// document marks the fields to sign with a signing service, which finds
/// them by their text.
pub(crate) fn strip_white_text(content: &[u8]) -> (Vec<u8>, usize) {
    let n = content.len();
    let mut pos = 0;
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    let (mut white, mut saved) = (false, Vec::new());
    // The operands so far, since the last operator:
    let (mut first, mut numbers, mut other): (Option<usize>, Vec<f64>, bool) =
        (None, Vec::new(), false);
    while pos < n {
        let spaces = content[pos..].iter().take_while(|b| is_space(**b)).count();
        if spaces > 0 {
            pos += spaces;
            continue;
        }
        if content[pos] == b'%' {
            pos += content[pos..]
                .iter()
                .take_while(|b| !matches!(b, b'\r' | b'\n'))
                .count();
            continue;
        }
        let start = pos;
        if content[pos] == b'(' {
            // A string, whose parentheses nest:
            pos += 1;
            let mut depth = 1;
            while depth > 0 && pos < n {
                match content[pos] {
                    b'\\' if pos + 1 < n => pos += 2,
                    b'\\' => break,
                    b'(' => {
                        depth += 1;
                        pos += 1;
                    },
                    b')' => {
                        depth -= 1;
                        pos += 1;
                    },
                    _ => {
                        pos += content[pos..]
                            .iter()
                            .take_while(|b| !matches!(b, b'\\' | b'(' | b')'))
                            .count();
                    },
                }
            }
        } else if let Some(length) = delimiter_at(content, pos) {
            if !matches!(content[pos], b'[' | b']' | b'<' | b'(') {
                other = true;
            }
            pos += length;
        } else if let Some(length) = word_at(content, pos) {
            let token = &content[pos..pos + length];
            pos += length;
            if let Some(number) = number(token) {
                numbers.push(number);
            } else {
                // An operator:
                match token {
                    b"q" => saved.push(white),
                    b"Q" => {
                        if let Some(state) = saved.pop() {
                            white = state;
                        }
                    },
                    b"g" => white = numbers == [1.0],
                    b"rg" => white = numbers == [1.0, 1.0, 1.0],
                    b"k" => white = numbers == [0.0, 0.0, 0.0, 0.0],
                    b"sc" | b"scn" => {
                        white = !other && (numbers == [1.0] || numbers == [1.0, 1.0, 1.0]);
                    },
                    b"Tj" | b"TJ" if white => cuts.push((first.unwrap_or(start), pos)),
                    b"BI" => {
                        // An inline image: skip its data.
                        if let Some(end) = skip_until(content, pos, b"ID", false) {
                            pos = end;
                        }
                        if let Some(end) = skip_until(content, pos, b"EI", true) {
                            pos = end;
                        }
                    },
                    _ => {},
                }
                (first, other) = (None, false);
                numbers.clear();
                continue;
            }
        } else {
            pos += 1; // A stray delimiter.
        }
        first.get_or_insert(start);
    }
    let mut result = content.to_vec();
    for (from, to) in cuts.iter().rev() {
        result.drain(*from..*to);
    }
    (result, cuts.len())
}

/// Returns the length of a dictionary bracket, a hexadecimal string, an
/// array or procedure bracket, or a name, at `pos`.
fn delimiter_at(content: &[u8], pos: usize) -> Option<usize> {
    let rest = &content[pos..];
    if rest.starts_with(b"<<") || rest.starts_with(b">>") {
        return Some(2);
    }
    match rest[0] {
        b'<' => rest.iter().position(|b| *b == b'>').map(|end| end + 1),
        b'[' | b']' | b'{' | b'}' => Some(1),
        b'/' => Some(1 + rest[1..].iter().take_while(|b| !is_delimiter(**b)).count()),
        _ => None,
    }
}

/// Returns the length of a word (an operator or a number) at `pos`.
fn word_at(content: &[u8], pos: usize) -> Option<usize> {
    let length = content[pos..]
        .iter()
        .take_while(|b| !is_delimiter(**b))
        .count();
    (length > 0).then_some(length)
}

/// Returns a word as a number, if it's one: `1`, `-0.5`, `.5`, `1.`.
fn number(word: &[u8]) -> Option<f64> {
    let digits = word
        .strip_prefix(b"+")
        .or_else(|| word.strip_prefix(b"-"))
        .unwrap_or(word);
    let (whole, fraction) = match digits.iter().position(|b| *b == b'.') {
        Some(dot) => (&digits[..dot], Some(&digits[dot + 1..])),
        None => (digits, None),
    };
    let all_digits = |part: &[u8]| part.iter().all(u8::is_ascii_digit);
    let valid = all_digits(whole)
        && fraction.is_none_or(all_digits)
        && (!whole.is_empty() || fraction.is_some_and(|f| !f.is_empty()));
    if !valid {
        return None;
    }
    let mut text = std::str::from_utf8(word).ok()?.to_string();
    if text.ends_with('.') {
        text.push('0');
    }
    text.parse().ok()
}

/// Returns where a white-space byte, then `keyword`, then a white-space
/// byte (or, if `at_end`, the end of the content) next occur, at or after
/// `from`: just after the keyword's closing white space, or just after the
/// keyword itself if `at_end`.
fn skip_until(content: &[u8], from: usize, keyword: &[u8], at_end: bool) -> Option<usize> {
    let mut at = from;
    while at + 1 + keyword.len() <= content.len() {
        let after = at + 1 + keyword.len();
        if is_space(content[at]) && &content[at + 1..after] == keyword {
            if at_end {
                if after == content.len() || is_space(content[after]) {
                    return Some(after);
                }
            } else if after < content.len() && is_space(content[after]) {
                return Some(after + 1);
            }
        }
        at += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(content: &str) -> (String, usize) {
        let (result, count) = strip_white_text(content.as_bytes());
        (String::from_utf8(result).unwrap(), count)
    }

    #[test]
    fn strips_white_text() {
        assert_eq!(
            strip("1 g BT (hidden) Tj ET 0 g BT (shown) Tj ET"),
            ("1 g BT  ET 0 g BT (shown) Tj ET".into(), 1)
        );
        assert_eq!(
            strip("1 1 1 rg BT [(a) -20 (b)] TJ ET"),
            ("1 1 1 rg BT  ET".into(), 1)
        );
        assert_eq!(
            strip("0 0 0 0 k BT (x) Tj ET"),
            ("0 0 0 0 k BT  ET".into(), 1)
        );
    }

    #[test]
    fn keeps_other_text() {
        let content = "0.5 g BT (gray) Tj ET 1 0 0 rg BT (red) Tj ET";
        assert_eq!(strip(content), (content.into(), 0));
    }

    #[test]
    fn restores_saved_colors() {
        assert_eq!(
            strip("0 g q 1 g BT (a) Tj ET Q BT (b) Tj ET"),
            ("0 g q 1 g BT  ET Q BT (b) Tj ET".into(), 1)
        );
    }

    #[test]
    fn keeps_patterns() {
        let content = "/P1 1 scn BT (a) Tj ET";
        assert_eq!(strip(content), (content.into(), 0));
        assert_eq!(strip("1 scn BT (a) Tj ET"), ("1 scn BT  ET".into(), 1));
    }

    #[test]
    fn reads_nested_strings_and_comments() {
        assert_eq!(
            strip("1 g % a comment (\nBT (a (b) \\) c) Tj ET"),
            ("1 g % a comment (\nBT  ET".into(), 1)
        );
    }

    #[test]
    fn skips_inline_images() {
        let content = "1 g BI /W 1 /H 1 ID \x01(Tj EI BT (a) Tj ET";
        assert_eq!(
            strip(content),
            ("1 g BI /W 1 /H 1 ID \x01(Tj EI BT  ET".into(), 1)
        );
    }

    #[test]
    fn reads_numbers() {
        assert_eq!(number(b"1"), Some(1.0));
        assert_eq!(number(b"1."), Some(1.0));
        assert_eq!(number(b"-.5"), Some(-0.5));
        assert_eq!(number(b"."), None);
        assert_eq!(number(b"Tj"), None);
    }

    #[test]
    fn finds_front_matter() {
        assert_eq!(
            front_matter("---\nattach: a.pdf\n---\n# Title\n"),
            Some("attach: a.pdf")
        );
        assert_eq!(front_matter("--- \na: 1\nb: 2\n...\n"), Some("a: 1\nb: 2"));
        assert_eq!(front_matter("# Title\n---\na: 1\n---\n"), None);
        assert_eq!(front_matter("---\na: 1\n---"), None);
    }

    #[test]
    fn strips_page_contents() {
        let qdf = b"%% Contents for page 1\n4 0 obj\n<< >>\nstream\n1 g BT (a) Tj ET\nendstream\nendobj\n";
        assert_eq!(
            strip_page_contents(qdf),
            b"%% Contents for page 1\n4 0 obj\n<< >>\nstream\n1 g BT  ET\nendstream\nendobj\n"
        );
    }
}
