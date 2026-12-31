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
/// file writes it, such as `yes` as `true`.
#[derive(Clone, Debug, PartialEq)]
struct Rewritten {
    /// The file that gives the value.
    path: PathBuf,
    /// The text of the value's placeholder, as the file writes it.
    name: String,
    /// The value, as the file writes it.
    written: String,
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
        write!(
            f,
            "`{path}` gives `{name}` as `{written}`, which is filled in as \
             `{filled}`; quote it to fill it in as written"
        )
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
    /// A number is filled in as the file writes it: `8800`, `1.50`. A
    /// placeholder whose text the file gives no value (`date of signing:`,
    /// `~`, or `null`) is left open. A boolean is filled in as `true` or
    /// `false`, which can differ from how the file writes it, as
    /// [`crate::check`] warns: `yes` as `true`.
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
        let written: BTreeMap<String, Option<String>> = if mapping
            .values()
            .all(|value| value.is_string() || value.is_null())
        {
            BTreeMap::new()
        } else {
            serde_saphyr::from_str(text).map_err(|error| error.to_string())?
        };
        for (name, value) in mapping {
            let key = normalize(&name);
            values.rewritten.remove(&key);
            // No value leaves the placeholder open, rather than fill it in
            // with nothing:
            if value.is_null() {
                values.values.remove(&key);
                continue;
            }
            let as_written = written.get(&name).cloned().flatten();
            // A number is filled in as it's written, rather than as the
            // number that YAML reads, `1.5` for `1.50`:
            if value.is_number()
                && let Some(written) = as_written
            {
                values.values.insert(key, Value::String(written));
                continue;
            }
            if let Value::Bool(boolean) = value
                && let Some(written) = as_written
            {
                let filled = boolean.to_string();
                if written != filled {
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

    /// Returns the values as text, by name, for the filter: a boolean as
    /// `true` or `false`.
    pub(crate) fn to_map(&self) -> BTreeMap<String, String> {
        self.values
            .iter()
            .map(|(key, value)| (key.clone(), text_of(value)))
            .collect()
    }

    /// Returns the values as [`to_map`](Self::to_map) does, with a marker
    /// in place of each value that the filter fills in otherwise than as
    /// it's written; and each marker, with what to warn about if the
    /// marker is filled in. A marker is letters and digits alone, which
    /// the filter writes into the markup as they are.
    pub(crate) fn to_marked_map(&self) -> (BTreeMap<String, String>, Vec<(String, String)>) {
        let mut values = self.to_map();
        let mut markers = Vec::new();
        for (index, (key, rewritten)) in self.rewritten.iter().enumerate() {
            let marker = format!("engross{index}rewritten");
            values.insert(key.clone(), marker.clone());
            markers.push((marker, rewritten.to_string()));
        }
        (values, markers)
    }
}

/// Returns a value as the filter fills it in: text as it is, and a boolean
/// as `true` or `false`.
fn text_of(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        value => value.to_string(),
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

    /// Returns the values that the filter fills in, as a JSON object.
    fn json(values: &Values) -> String {
        serde_json::to_string(&values.to_map()).unwrap()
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
            json(&values),
            r#"{"date of signing":"December 31, 2026","shares":"8800","units":"88,000"}"#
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
        assert_eq!(json(&values), r#"{"date":"two"}"#);
    }

    /// Returns the warnings about the values that are filled in otherwise
    /// than as they're written.
    fn warnings(values: &Values) -> Vec<String> {
        let (_, markers) = values.to_marked_map();
        markers.into_iter().map(|(_, warning)| warning).collect()
    }

    #[test]
    fn warns_about_values_filled_in_otherwise() {
        let values = from_yaml("Shares: 8800\nrate: 1.50\nconsent: yes\nagreed: True\n").unwrap();
        assert_eq!(
            warnings(&values),
            [
                "`values.yaml` gives `agreed` as `True`, which is filled in as \
                 `true`; quote it to fill it in as written",
                "`values.yaml` gives `consent` as `yes`, which is filled in as \
                 `true`; quote it to fill it in as written",
            ]
        );
    }

    #[test]
    fn fills_in_numbers_as_written() {
        let values = from_yaml(
            "shares: 8800\nrate: 1.50\ncard: 4111111111111111\nhex: 0x1F\n\
             minus: -7\nexponent: 1e3\n",
        )
        .unwrap();
        assert_eq!(
            json(&values),
            r#"{"card":"4111111111111111","exponent":"1e3","hex":"0x1F","minus":"-7","rate":"1.50","shares":"8800"}"#
        );
        assert!(warnings(&values).is_empty());
    }

    #[test]
    fn leaves_placeholders_without_a_value_open() {
        let values = from_yaml("date of signing:\nnone: ~\nunset: null\nempty: \"\"\n").unwrap();
        assert_eq!(json(&values), r#"{"empty":""}"#);
        assert!(warnings(&values).is_empty());

        // The last value given for a placeholder is the one that counts:
        let values = from_yaml("Date: one\ndate:\n").unwrap();
        assert!(values.is_empty());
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
        let mut values = from_yaml("Consent: yes\n").unwrap();
        values.insert("consent", "yes");
        assert!(warnings(&values).is_empty());

        let mut values = from_yaml("consent: yes\n").unwrap();
        values.extend(from_yaml("Consent: \"yes\"\n").unwrap());
        assert!(warnings(&values).is_empty());
    }

    #[test]
    fn marks_values_filled_in_otherwise() {
        let values = from_yaml("consent: yes\nunits: \"88,000\"\n").unwrap();
        let (marked, markers) = values.to_marked_map();
        assert_eq!(
            serde_json::to_string(&marked).unwrap(),
            r#"{"consent":"engross0rewritten","units":"88,000"}"#
        );
        assert_eq!(markers.len(), 1);
        assert_eq!(markers[0].0, "engross0rewritten");
        assert_eq!(json(&values), r#"{"consent":"true","units":"88,000"}"#);
    }
}
