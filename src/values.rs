// This is free and unencumbered software released into the public domain.

//! The values to fill in placeholders with.

use crate::Error;
use serde_json::{Map, Value};
use std::{
    collections::BTreeMap,
    fmt, fs,
    path::{Path, PathBuf},
};

/// Values to fill in placeholders with, by the texts of the placeholders:
/// `date of signing` fills in `[date of signing]`. The case of a text, and
/// how it's spaced, don't matter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Values {
    /// The values, by the texts of their placeholders, as [`normalize`]
    /// gives them.
    values: BTreeMap<String, Value>,
    /// The values that the filter fills in otherwise than as they're
    /// written, by the same texts.
    rewritten: BTreeMap<String, Rewritten>,
}

/// A value from a YAML file that the filter fills in otherwise than as the
/// file writes it, such as `8800` as `8800.0`.
#[derive(Clone, Debug, PartialEq)]
struct Rewritten {
    /// The file that gives the value.
    path: PathBuf,
    /// The text of the value's placeholder, as the file writes it.
    name: String,
    /// The value, as the file writes it, unless the file gives no value.
    written: Option<String>,
    /// The value, as the filter fills it in.
    filled: String,
}

impl fmt::Display for Rewritten {
    /// Writes what to warn about, if the value is filled in.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            name,
            written,
            filled,
            ..
        } = self;
        let path = self.path.display();
        match written {
            Some(written) => write!(
                f,
                "`{path}` gives `{name}` as `{written}`, which is filled in as \
                 `{filled}`; quote it to fill it in as written"
            ),
            None => write!(
                f,
                "`{path}` gives `{name}` no value, which is filled in as \
                 `{filled}`; give it one, or leave it out to leave its \
                 placeholder open"
            ),
        }
    }
}

impl Values {
    /// Returns no values.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads values from a YAML file that maps the texts of placeholders to
    /// their values, which are text, numbers, or booleans:
    ///
    /// ```yaml
    /// date of signing: December 31, 2026
    /// number of units: "88,000"
    /// ```
    ///
    /// The filter fills in a number, a boolean, or no value as Lua writes
    /// it, which can differ from how the file writes it, as [`crate::check`]
    /// warns: `8800` as `8800.0`, and no value as `userdata: 0x0`.
    ///
    /// # Errors
    ///
    /// Returns an error if the file can't be read, or isn't such a mapping.
    pub fn from_yaml_file(path: &Path) -> Result<Self, Error> {
        let text = fs::read_to_string(path).map_err(|source| Error::Read {
            path: path.into(),
            source,
        })?;
        Self::from_yaml(&text, path).map_err(|message| Error::Values {
            path: path.into(),
            message,
        })
    }

    /// Reads values from YAML text, as [`Values::from_yaml_file`] does,
    /// from the file `path`.
    fn from_yaml(text: &str, path: &Path) -> Result<Self, String> {
        let mut values = Self::new();
        // An empty file, or one with only comments, has no values:
        if text.lines().all(|line| {
            let line = line.trim();
            line.is_empty() || line.starts_with('#') || line == "---"
        }) {
            return Ok(values);
        }
        let mapping: Map<String, Value> = match serde_saphyr::from_str(text) {
            Ok(Value::Object(mapping)) => mapping,
            Ok(Value::Null) => Map::new(),
            Ok(_) => return Err("it isn't a mapping of placeholders to values".into()),
            Err(error) => return Err(error.to_string()),
        };
        if let Some((name, _)) = mapping
            .iter()
            .find(|(_, value)| value.is_array() || value.is_object())
        {
            return Err(format!(
                "the value of `{name}` isn't text, a number, or a boolean"
            ));
        }
        // The values as the file writes them, to tell which ones the filter
        // fills in otherwise:
        let written: BTreeMap<String, Option<String>> = if mapping.values().all(Value::is_string) {
            BTreeMap::new()
        } else {
            serde_saphyr::from_str(text).map_err(|error| error.to_string())?
        };
        for (name, value) in mapping {
            let key = normalize(&name);
            values.rewritten.remove(&key);
            if !value.is_string() {
                let written = written.get(&name).cloned().flatten();
                let filled = filled(&value);
                if written.as_deref() != Some(filled.as_str()) {
                    let path = path.into();
                    let rewritten = Rewritten {
                        path,
                        name,
                        written,
                        filled,
                    };
                    values.rewritten.insert(key.clone(), rewritten);
                }
            }
            values.values.insert(key, value);
        }
        Ok(values)
    }

    /// Sets the value of a placeholder, over any that it had.
    pub fn insert(&mut self, name: &str, value: impl Into<String>) {
        let key = normalize(name);
        self.rewritten.remove(&key);
        self.values.insert(key, Value::String(value.into()));
    }

    /// Sets the values of another set of values, over any that these had.
    pub fn extend(&mut self, other: Values) {
        for key in other.values.keys() {
            self.rewritten.remove(key);
        }
        self.values.extend(other.values);
        self.rewritten.extend(other.rewritten);
    }

    /// Returns whether there are no values.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Returns the values as a JSON object, for the filter.
    pub(crate) fn to_json(&self) -> String {
        serde_json::to_string(&self.values).expect("values serialize")
    }

    /// Returns the values as a JSON object, for the filter, with a marker
    /// in place of each value that the filter fills in otherwise than as
    /// it's written; and each marker, with what to warn about if the
    /// marker is filled in. A marker is letters and digits alone, which
    /// Pandoc writes into the markup as they are.
    pub(crate) fn to_marked_json(&self) -> (String, Vec<(String, String)>) {
        let mut values = self.values.clone();
        let mut markers = Vec::new();
        for (index, (key, rewritten)) in self.rewritten.iter().enumerate() {
            let marker = format!("engross{index}rewritten");
            values.insert(key.clone(), Value::String(marker.clone()));
            markers.push((marker, rewritten.to_string()));
        }
        let json = serde_json::to_string(&values).expect("values serialize");
        (json, markers)
    }
}

/// Returns the text that the filter fills in for a value that isn't text:
/// Lua's `tostring` of the value that Pandoc's `pandoc.json.decode` gives.
fn filled(value: &Value) -> String {
    match value {
        Value::Number(number) => lua_number(number.as_f64().unwrap_or_default()),
        Value::Bool(value) => value.to_string(),
        // Pandoc gives a null as a userdata, which isn't nil, so the filter
        // fills it in, as this:
        _ => "userdata: 0x0".into(),
    }
}

/// Returns a number as the filter fills it in. Pandoc gives each number as
/// a double, without a negative zero, which Lua writes with `%.14g`, and
/// with `.0` after it if it then looks like a whole number.
fn lua_number(number: f64) -> String {
    let number = if number == 0.0 { 0.0 } else { number };
    // `%g` writes a number as `%e` does if its exponent, once rounded to
    // the precision, is below -4 or isn't below the precision, and as `%f`
    // does otherwise, without trailing zeros either way:
    let scientific = format!("{number:.13e}");
    let (mantissa, exponent) = scientific.split_once('e').expect("an exponent");
    let exponent: i32 = exponent.parse().expect("an exponent");
    let text = if (-4..14).contains(&exponent) {
        let decimals = (13 - exponent).unsigned_abs() as usize;
        without_zeros(&format!("{number:.decimals$}")).to_string()
    } else {
        let sign = if exponent < 0 { '-' } else { '+' };
        let mantissa = without_zeros(mantissa);
        format!("{mantissa}e{sign}{:02}", exponent.unsigned_abs())
    };
    if text
        .bytes()
        .all(|byte| byte == b'-' || byte.is_ascii_digit())
    {
        text + ".0"
    } else {
        text
    }
}

/// Returns a decimal without the zeros at the end of its fraction, nor its
/// point if nothing is left after it.
fn without_zeros(text: &str) -> &str {
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.')
    } else {
        text
    }
}

/// Returns the text of a placeholder as the filter compares it: with each
/// run of spaces as one space, without spaces at its ends, in lowercase.
fn normalize(text: &str) -> String {
    text.split_ascii_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads values from YAML text, as if from `values.yaml`.
    fn from_yaml(text: &str) -> Result<Values, String> {
        Values::from_yaml(text, Path::new("values.yaml"))
    }

    #[test]
    fn normalizes_names() {
        assert_eq!(normalize("  Date  of\tSigning "), "date of signing");
    }

    #[test]
    fn reads_yaml() {
        let values =
            from_yaml("Date of Signing: December 31, 2026\nunits: \"88,000\"\nshares: 8800\n")
                .unwrap();
        assert_eq!(
            values.to_json(),
            r#"{"date of signing":"December 31, 2026","shares":8800,"units":"88,000"}"#
        );
    }

    #[test]
    fn reads_empty_yaml() {
        assert!(from_yaml("").unwrap().is_empty());
        assert!(from_yaml("# nothing\n").unwrap().is_empty());
    }

    #[test]
    fn rejects_other_yaml() {
        assert!(from_yaml("- a\n- b\n").is_err());
        assert!(from_yaml("a: [1, 2]\n").is_err());
    }

    #[test]
    fn sets_values_over_others() {
        let mut values = from_yaml("Date: one\n").unwrap();
        values.insert("date", "two");
        assert_eq!(values.to_json(), r#"{"date":"two"}"#);
    }

    /// Returns the warnings about the values that are filled in otherwise
    /// than as they're written.
    fn warnings(values: &Values) -> Vec<String> {
        let (_, markers) = values.to_marked_json();
        markers.into_iter().map(|(_, warning)| warning).collect()
    }

    #[test]
    fn writes_numbers_as_lua_does() {
        // As Pandoc 3.13's filter filled them in:
        for (number, text) in [
            (8800.0, "8800.0"),
            (-7.0, "-7.0"),
            (1.5, "1.5"),
            (0.1, "0.1"),
            (-0.0, "0.0"),
            (1e-5, "1e-05"),
            (1e14, "1e+14"),
            (1e21, "1e+21"),
            (12_345_678_901_234.0, "12345678901234.0"),
            (123_456_789_012_345.0, "1.2345678901234e+14"),
            (4_111_111_111_111_111.0, "4.1111111111111e+15"),
            (std::f64::consts::PI, "3.1415926535898"),
        ] {
            assert_eq!(lua_number(number), text, "{number}");
        }
    }

    #[test]
    fn warns_about_values_filled_in_otherwise() {
        let values = from_yaml(
            "Shares: 8800\nrate: 1.50\nconsent: yes\nagreed: True\n\
             date of signing:\nnone: ~\n",
        )
        .unwrap();
        assert_eq!(
            warnings(&values),
            [
                "`values.yaml` gives `agreed` as `True`, which is filled in as \
                 `true`; quote it to fill it in as written",
                "`values.yaml` gives `consent` as `yes`, which is filled in as \
                 `true`; quote it to fill it in as written",
                "`values.yaml` gives `date of signing` no value, which is \
                 filled in as `userdata: 0x0`; give it one, or leave it out to \
                 leave its placeholder open",
                "`values.yaml` gives `none` no value, which is filled in as \
                 `userdata: 0x0`; give it one, or leave it out to leave its \
                 placeholder open",
                "`values.yaml` gives `rate` as `1.50`, which is filled in as \
                 `1.5`; quote it to fill it in as written",
                "`values.yaml` gives `Shares` as `8800`, which is filled in as \
                 `8800.0`; quote it to fill it in as written",
            ]
        );
    }

    #[test]
    fn warns_about_no_values_filled_in_as_written() {
        let values = from_yaml(
            "text: words\nquoted: \"8800\"\nratio: 1.5\nflag: true\n\
             off: false\n",
        )
        .unwrap();
        assert!(warnings(&values).is_empty());
    }

    #[test]
    fn warns_about_no_values_set_over_others() {
        let mut values = from_yaml("Shares: 8800\n").unwrap();
        values.insert("shares", "8800");
        assert!(warnings(&values).is_empty());

        let mut values = from_yaml("shares: 8800\n").unwrap();
        values.extend(from_yaml("Shares: \"8800\"\n").unwrap());
        assert!(warnings(&values).is_empty());
    }

    #[test]
    fn marks_values_filled_in_otherwise() {
        let values = from_yaml("shares: 8800\nunits: \"88,000\"\n").unwrap();
        let (json, markers) = values.to_marked_json();
        assert_eq!(json, r#"{"shares":"engross0rewritten","units":"88,000"}"#);
        assert_eq!(markers.len(), 1);
        assert_eq!(markers[0].0, "engross0rewritten");
        assert_eq!(values.to_json(), r#"{"shares":8800,"units":"88,000"}"#);
    }
}
