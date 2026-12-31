// This is free and unencumbered software released into the public domain.

//! Repairs a QDF file after edits, as qpdf's `fix-qdf` program does.
//!
//! A QDF file is the plain form of a PDF that qpdf writes, to edit as text:
//! its objects are numbered in order, each on lines of its own, and the
//! length of each stream is an object of its own, right after the stream.
//! An edit to a stream makes its length wrong, and the offsets of the
//! objects after it, which repairing the file makes right again, line by
//! line, without reading it as a PDF.

/// Returns the QDF file `qdf` repaired: the length of each stream, the
/// offset of each object in the cross-reference table, and the trailer's
/// size and offset of the table, made right again after edits to the
/// streams. The file has no object streams, as engross writes it.
pub(crate) fn fix(qdf: &[u8]) -> Result<Vec<u8>, String> {
    enum State {
        Top,
        InObject,
        InStream,
        AfterStream,
        InLength,
        AtXref,
        BeforeTrailer,
        InTrailer,
        Done,
    }
    use State::*;

    let mut out = Vec::with_capacity(qdf.len() + 64);
    let mut state = Top;
    // Where the next line starts, in the repaired file:
    let mut offset = 0;
    // Where each object starts, from the first:
    let mut objects: Vec<usize> = Vec::new();
    let (mut stream_start, mut stream_length, mut xref_offset) = (0, 0, 0);

    for (index, line) in qdf.split_inclusive(|byte| *byte == b'\n').enumerate() {
        let number = index + 1;
        let at = offset;
        offset += line.len();
        match state {
            Top => {
                if next_object(&mut objects, line, at, number)? {
                    state = InObject;
                } else if line == b"xref\n" {
                    xref_offset = at;
                    state = AtXref;
                }
                out.extend_from_slice(line);
            },
            InObject => {
                out.extend_from_slice(line);
                if line == b"stream\n" {
                    stream_start = offset;
                    state = InStream;
                } else if line == b"endobj\n" {
                    state = Top;
                } else if contains(line, b"/Type /ObjStm") || contains(line, b"/Type /XRef") {
                    return Err(format!(
                        "line {number}: an object stream or a cross-reference stream"
                    ));
                }
            },
            InStream => {
                if line == b"endstream\n" {
                    stream_length = at - stream_start;
                    state = AfterStream;
                }
                out.extend_from_slice(line);
            },
            AfterStream => {
                // The line break before `endstream` isn't the stream's:
                if line == b"%QDF: ignore_newline\n" {
                    stream_length = stream_length.saturating_sub(1);
                } else if next_object(&mut objects, line, at, number)? {
                    state = InLength;
                }
                out.extend_from_slice(line);
            },
            InLength => {
                let digits = line.strip_suffix(b"\n").unwrap_or(b"");
                if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
                    return Err(format!("line {number}: expected integer"));
                }
                let length = format!("{stream_length}\n");
                offset = offset - line.len() + length.len();
                out.extend_from_slice(length.as_bytes());
                state = Top;
            },
            AtXref => {
                // In place of the table, one made of the objects' offsets:
                out.extend_from_slice(format!("0 {}\n", objects.len() + 1).as_bytes());
                out.extend_from_slice(b"0000000000 65535 f \n");
                for at in &objects {
                    out.extend_from_slice(format!("{at:010} 00000 n \n").as_bytes());
                }
                state = BeforeTrailer;
            },
            BeforeTrailer => {
                if line == b"trailer <<\n" {
                    out.extend_from_slice(line);
                    state = InTrailer;
                }
            },
            InTrailer => {
                if is_size(line) {
                    out.extend_from_slice(format!("  /Size {}\n", objects.len() + 1).as_bytes());
                } else {
                    out.extend_from_slice(line);
                }
                if line == b">>\n" {
                    out.extend_from_slice(format!("startxref\n{xref_offset}\n%%EOF\n").as_bytes());
                    state = Done;
                }
            },
            Done => {},
        }
    }
    Ok(out)
}

/// Whether `line`, the `number`th, begins the next object, after those
/// that start at `objects`; if so, adds where it starts, `at`. Fails if it
/// begins another object.
fn next_object(
    objects: &mut Vec<usize>,
    line: &[u8],
    at: usize,
    number: usize,
) -> Result<bool, String> {
    match object_number(line) {
        None => Ok(false),
        Some(found) if found == objects.len() + 1 => {
            objects.push(at);
            Ok(true)
        },
        Some(_) => Err(format!(
            "line {number}: expected object {}",
            objects.len() + 1
        )),
    }
}

/// Returns the number of the object that a line such as `12 0 obj` begins.
fn object_number(line: &[u8]) -> Option<usize> {
    let digits = line.strip_suffix(b" 0 obj\n")?;
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(digits).ok()?.parse().ok()
}

/// Whether a line is the trailer's `/Size`, as qpdf writes it.
fn is_size(line: &[u8]) -> bool {
    line.strip_prefix(b"  /Size ")
        .and_then(|rest| rest.strip_suffix(b"\n"))
        .is_some_and(|digits| !digits.is_empty() && digits.iter().all(u8::is_ascii_digit))
}

/// Whether `text` contains `needle`.
fn contains(text: &[u8], needle: &[u8]) -> bool {
    text.windows(needle.len()).any(|window| window == needle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    /// Reads a file of the fixtures, which qpdf 12.4.2 and its `fix-qdf`
    /// wrote, from a PDF whose pages have white text.
    fn fixture(name: &str) -> Vec<u8> {
        fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/qdf")
                .join(name),
        )
        .unwrap()
    }

    #[test]
    fn repairs_as_fix_qdf_does() {
        assert_eq!(fix(&fixture("edited.qdf")).unwrap(), fixture("fixed.qdf"));
    }

    #[test]
    fn leaves_a_sound_file_as_it_is() {
        let qdf = fixture("written.qdf");
        assert_eq!(fix(&qdf).unwrap(), qdf);
    }

    #[test]
    fn checks_the_order_of_objects() {
        let qdf = b"%PDF-1.3\n1 0 obj\n<< >>\nendobj\n3 0 obj\n<< >>\nendobj\n";
        assert_eq!(fix(qdf), Err("line 5: expected object 2".into()));
    }

    #[test]
    fn checks_lengths() {
        let qdf = b"1 0 obj\n<< /Length 2 0 R >>\nstream\nx\nendstream\nendobj\n2 0 obj\nx\n";
        assert_eq!(fix(qdf), Err("line 8: expected integer".into()));
    }

    #[test]
    fn reads_object_numbers() {
        assert_eq!(object_number(b"12 0 obj\n"), Some(12));
        assert_eq!(object_number(b"12 1 obj\n"), None);
        assert_eq!(object_number(b" 0 obj\n"), None);
        assert_eq!(object_number(b"x 0 obj\n"), None);
    }
}
