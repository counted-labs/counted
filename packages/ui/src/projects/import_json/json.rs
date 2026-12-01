//! A JSON tree read with bounds (docs/plans/json-import-security.md I3): objects keep their keys in
//! file order with duplicates, and every object, array, string and the whole tree are capped while
//! reading, so a hostile 5 MB input costs memory in proportion to its size.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::panic))]

use serde::de::{DeserializeSeed, Deserializer, Error as _, MapAccess, SeqAccess, Visitor};
use std::cell::Cell;
use std::fmt;

pub const MAX_KEYS: usize = 100;
pub const MAX_ITEMS: usize = 100_000;
pub const MAX_STRING_BYTES: usize = 8_000;
pub const MAX_NODES: usize = 750_000;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
}

/// Why the tree could not be read. `line` and `column` come from serde_json; the message never
/// does, since serde's messages can embed the whole offending value.
#[derive(Debug, Clone, PartialEq)]
pub enum ReadError {
    CutOff,
    Malformed { line: usize, column: usize },
    TooComplex { line: usize, column: usize },
}

const TOO_COMPLEX: &str = "counted-import-too-complex";

struct Budget(Cell<usize>);

impl Budget {
    fn take<E: serde::de::Error>(&self) -> Result<(), E> {
        let next = self.0.get().saturating_add(1);
        if next > MAX_NODES {
            return Err(E::custom(TOO_COMPLEX));
        }
        self.0.set(next);
        Ok(())
    }
}

struct Seed<'a>(&'a Budget);

impl<'de> DeserializeSeed<'de> for Seed<'_> {
    type Value = Json;
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Json, D::Error> {
        self.0.take()?;
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Seed<'_> {
    type Value = Json;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("JSON")
    }

    fn visit_unit<E>(self) -> Result<Json, E> {
        Ok(Json::Null)
    }
    fn visit_bool<E>(self, v: bool) -> Result<Json, E> {
        Ok(Json::Bool(v))
    }
    fn visit_i64<E>(self, v: i64) -> Result<Json, E> {
        Ok(Json::Num(v as f64))
    }
    fn visit_u64<E>(self, v: u64) -> Result<Json, E> {
        Ok(Json::Num(v as f64))
    }
    fn visit_f64<E>(self, v: f64) -> Result<Json, E> {
        Ok(Json::Num(v))
    }
    fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Json, E> {
        if v.len() > MAX_STRING_BYTES {
            return Err(E::custom(TOO_COMPLEX));
        }
        Ok(Json::Str(v.to_string()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Json, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element_seed(Seed(self.0))? {
            if items.len() == MAX_ITEMS {
                return Err(A::Error::custom(TOO_COMPLEX));
            }
            items.push(item);
        }
        Ok(Json::Arr(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Json, A::Error> {
        let mut pairs: Vec<(String, Json)> = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            if pairs.len() == MAX_KEYS || key.len() > MAX_STRING_BYTES {
                return Err(A::Error::custom(TOO_COMPLEX));
            }
            let value = map.next_value_seed(Seed(self.0))?;
            pairs.push((key, value));
        }
        Ok(Json::Obj(pairs))
    }
}

/// Reads one JSON value from `text` and nothing after it.
pub fn read(text: &str) -> Result<Json, ReadError> {
    let budget = Budget(Cell::new(0));
    let mut de = serde_json::Deserializer::from_str(text);
    let classify = |e: serde_json::Error| {
        let (line, column) = (e.line(), e.column());
        match e.classify() {
            serde_json::error::Category::Eof => ReadError::CutOff,
            serde_json::error::Category::Data if e.to_string().starts_with(TOO_COMPLEX) => {
                ReadError::TooComplex { line, column }
            }
            _ => ReadError::Malformed { line, column },
        }
    };
    let value = Seed(&budget).deserialize(&mut de).map_err(classify)?;
    de.end().map_err(classify)?;
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_keep_file_order_and_duplicates() {
        let tree = read(r#"{"b": 1, "a": 2, "b": 3}"#).unwrap();
        let Json::Obj(pairs) = tree else { panic!() };
        let keys: Vec<&str> = pairs.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, vec!["b", "a", "b"]);
    }

    #[test]
    fn a_cut_off_text_is_told_apart_from_a_malformed_one() {
        assert_eq!(read(r#"{"a": [1, 2"#), Err(ReadError::CutOff));
        assert!(matches!(read(r#"{"a": 1,}"#), Err(ReadError::Malformed { line: 1, .. })));
        assert!(matches!(read("{}{}"), Err(ReadError::Malformed { .. })));
    }

    #[test]
    fn numbers_out_of_range_and_lone_surrogates_are_malformed() {
        assert!(matches!(read(r#"{"a": 1e400}"#), Err(ReadError::Malformed { .. })));
        assert!(matches!(read(r#"{"a": "\ud800"}"#), Err(ReadError::Malformed { .. })));
        assert_eq!(read(r#"{"a": 1e-400}"#), Ok(Json::Obj(vec![("a".into(), Json::Num(0.0))])));
    }

    #[test]
    fn deep_nesting_is_refused_without_overflowing() {
        let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
        assert!(matches!(read(&deep), Err(ReadError::Malformed { .. })));
        let flood = "[".repeat(5_000_000);
        assert!(read(&flood).is_err());
    }

    #[test]
    fn an_object_of_101_keys_is_too_complex() {
        let keys: Vec<String> = (0..101).map(|i| format!("\"k{i}\": 0")).collect();
        let text = format!("{{\"x\": {{{}}}}}", keys.join(","));
        assert!(matches!(read(&text), Err(ReadError::TooComplex { .. })));
    }

    #[test]
    fn a_flood_of_tiny_values_stops_at_the_node_budget() {
        let text = format!("[{}0]", "0,".repeat(MAX_NODES));
        assert!(matches!(read(&text), Err(ReadError::TooComplex { .. })));
    }

    #[test]
    fn a_long_string_is_too_complex_and_its_value_never_reaches_the_error() {
        let secret = "s".repeat(MAX_STRING_BYTES + 1);
        let err = read(&format!(r#"{{"a": "{secret}"}}"#)).unwrap_err();
        assert!(matches!(err, ReadError::TooComplex { .. }));
        assert!(!format!("{err:?}").contains("sss"));
    }

    #[test]
    fn a_bom_is_not_json() {
        assert!(read("\u{FEFF}{}").is_err());
    }
}
