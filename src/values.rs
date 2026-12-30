// This is free and unencumbered software released into the public domain.

//! The values to fill in placeholders with.

use crate::Error;
use serde_json::{Map, Value};
use std::{collections::BTreeMap, fs, path::Path};

/// Values to fill in placeholders with, by the texts of the placeholders:
/// `date of signing` fills in `[date of signing]`. The case of a text, and
/// how it's spaced, don't matter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Values(BTreeMap<String, Value>);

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
    /// # Errors
    ///
    /// Returns an error if the file can't be read, or isn't such a mapping.
    pub fn from_yaml_file(path: &Path) -> Result<Self, Error> {
        let text = fs::read_to_string(path).map_err(|source| Error::Read {
            path: path.into(),
            source,
        })?;
        Self::from_yaml(&text).map_err(|message| Error::Values {
            path: path.into(),
            message,
        })
    }

    /// Reads values from YAML text, as [`Values::from_yaml_file`] does.
    fn from_yaml(text: &str) -> Result<Self, String> {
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
        for (name, value) in mapping {
            if value.is_array() || value.is_object() {
                return Err(format!(
                    "the value of `{name}` isn't text, a number, or a boolean"
                ));
            }
            values.0.insert(normalize(&name), value);
        }
        Ok(values)
    }

    /// Sets the value of a placeholder, over any that it had.
    pub fn insert(&mut self, name: &str, value: impl Into<String>) {
        self.0.insert(normalize(name), Value::String(value.into()));
    }

    /// Sets the values of another set of values, over any that these had.
    pub fn extend(&mut self, other: Values) {
        self.0.extend(other.0);
    }

    /// Returns whether there are no values.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns the values as a JSON object, for the filter.
    pub(crate) fn to_json(&self) -> String {
        serde_json::to_string(&self.0).expect("values serialize")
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

    #[test]
    fn normalizes_names() {
        assert_eq!(normalize("  Date  of\tSigning "), "date of signing");
    }

    #[test]
    fn reads_yaml() {
        let values = Values::from_yaml(
            "Date of Signing: December 31, 2026\nunits: \"88,000\"\nshares: 8800\n",
        )
        .unwrap();
        assert_eq!(
            values.to_json(),
            r#"{"date of signing":"December 31, 2026","shares":8800,"units":"88,000"}"#
        );
    }

    #[test]
    fn reads_empty_yaml() {
        assert!(Values::from_yaml("").unwrap().is_empty());
        assert!(Values::from_yaml("# nothing\n").unwrap().is_empty());
    }

    #[test]
    fn rejects_other_yaml() {
        assert!(Values::from_yaml("- a\n- b\n").is_err());
        assert!(Values::from_yaml("a: [1, 2]\n").is_err());
    }

    #[test]
    fn sets_values_over_others() {
        let mut values = Values::from_yaml("Date: one\n").unwrap();
        values.insert("date", "two");
        assert_eq!(values.to_json(), r#"{"date":"two"}"#);
    }
}
