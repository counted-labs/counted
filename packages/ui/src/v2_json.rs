//! The strict, byte-canonical JSON of the SPEC §15 notation, with the integer, amount, rate, id,
//! base64 and date forms of §15.2.1, and the extension map of §15.5.2. Reference code for the §16
//! vectors; nothing in the app calls it yet.

use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine as _,
};
use shared::time::Date;
use std::collections::HashSet;
use std::ops::RangeInclusive;
use uuid::Uuid;

/// A parsed JSON plaintext. An object keeps its keys in the order they were read or given, which
/// is the order the writer writes them in. No variant holds a fraction (SPEC §15 notation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Str(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

/// Why a reader refused a plaintext, each a "malformed" of SPEC §15.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Malformed {
    Utf8,
    Syntax,
    Whitespace,
    Escape,
    Number,
    Range,
    DuplicateKey,
    Depth,
    NotCanonical,
    Type,
    Form,
    MissingKey,
    KeyOrder,
    UnknownKey,
    Order,
    Empty,
    Truncated,
    Padding,
}

/// serde_json's recursion limit, which every built reader of these plaintexts already has.
const MAX_DEPTH: usize = 128;

/// `MAX_AMOUNT` in hundredths (SPEC §15.2.1, `lib.rs`:50).
pub const MAX_AMOUNT_CENTS: i64 = 100_000_000_000_000;
/// A key epoch, `amk_epoch`, a box-key index, a keyring page's a and `live`.
pub const EPOCHS: RangeInclusive<u64> = 0..=i32::MAX as u64;
/// `rev`, a roster sequence, an author sequence.
pub const REVS: RangeInclusive<u64> = 0..=i64::MAX as u64;
/// The manifest's `mepoch`.
pub const MEPOCHS: RangeInclusive<u64> = 1..=i64::MAX as u64;
/// A format number, an extension type.
pub const U16S: RangeInclusive<u64> = 1..=u16::MAX as u64;
/// The largest integer, in magnitude, of a JSON plaintext: I-JSON's (RFC 7493 §2.2), exact in a
/// JavaScript number (SPEC §15 notation, backlog 0.140).
pub const MAX_JSON_INT: u64 = (1 << 53) - 1;
/// `at`, seconds since the epoch.
pub const TIMES: RangeInclusive<u64> = 0..=MAX_JSON_INT;
/// A rule's `interval`, the `u32` of `Rule`.
pub const INTERVALS: RangeInclusive<u64> = 1..=u32::MAX as u64;
/// A rule's `ends.value` after a count, the `u32` of `Ends::After`.
pub const OCCURRENCES: RangeInclusive<u64> = 0..=u32::MAX as u64;
/// A rule's `next`, the `u32` of `RecurringPayload`.
pub const NEXTS: RangeInclusive<u64> = 0..=u32::MAX as u64;
/// A history entry's `target.rev`, `rev` within the JSON bound.
pub const TARGET_REVS: RangeInclusive<u64> = 1..=MAX_JSON_INT;
/// A payment-method copy's `sourceRev` (backlog 0.176 (d)).
pub const SOURCE_REVS: RangeInclusive<u64> = 1..=MAX_JSON_INT;

pub fn write(value: &Value) -> String {
    let mut out = String::new();
    write_into(&mut out, value);
    out
}

pub fn write_padded(value: &Value) -> String {
    shared::pad_json(write(value))
}

fn write_into(out: &mut String, value: &Value) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Int(n) => out.push_str(&n.to_string()),
        Value::Str(text) => write_str(out, text),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_into(out, item);
            }
            out.push(']');
        }
        Value::Object(entries) => {
            out.push('{');
            for (i, (key, value)) in entries.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_str(out, key);
                out.push(':');
                write_into(out, value);
            }
            out.push('}');
        }
    }
}

fn write_str(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// The reader of SPEC §15 notation: refuses directly anything off the writer's form, then
/// re-serialises what it parsed and refuses the plaintext unless the bytes are equal.
pub fn read(bytes: &[u8]) -> Result<Value, Malformed> {
    let value = parse(bytes)?;
    if write(&value).as_bytes() != bytes {
        return Err(Malformed::NotCanonical);
    }
    Ok(value)
}

/// [`read`] for a slot the table of SPEC §15.2 pads: the trailing spaces are the padding, and
/// their length is exactly what `pad_json` gives the bytes before them (backlog 37.42).
pub fn read_padded(bytes: &[u8]) -> Result<Value, Malformed> {
    read_padded_within(bytes, usize::MAX)
}

/// The length SPEC §5.3 pads `len` bytes to under a cap whose largest fitting plaintext is
/// `largest`: `pad_json`'s, never past `largest`, and nothing added to a longer plaintext.
fn padded_len_within(len: usize, largest: usize) -> usize {
    len.max(256).next_power_of_two().min(largest).max(len)
}

/// SPEC §5.3, §15.2.
pub fn write_padded_within(value: &Value, largest: usize) -> String {
    let mut json = write(value);
    let target = padded_len_within(json.len(), largest);
    json.push_str(&" ".repeat(target - json.len()));
    json
}

/// [`read_padded`] for a slot padded within its cap: a slot padded within the cap keeps its own
/// rule (SPEC §15.2.1).
pub fn read_padded_within(bytes: &[u8], largest: usize) -> Result<Value, Malformed> {
    let end = bytes.iter().rposition(|&b| b != b' ').map_or(0, |last| last + 1);
    let value = read(&bytes[..end])?;
    if bytes.len() != padded_len_within(end, largest) {
        return Err(Malformed::Padding);
    }
    Ok(value)
}

fn parse(bytes: &[u8]) -> Result<Value, Malformed> {
    std::str::from_utf8(bytes).map_err(|_| Malformed::Utf8)?;
    let mut parser = Parser { bytes, at: 0 };
    let value = parser.value(0)?;
    match parser.peek() {
        None => Ok(value),
        Some(_) => Err(parser.unexpected()),
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn unexpected(&self) -> Malformed {
        match self.peek() {
            Some(b' ' | b'\t' | b'\n' | b'\r') => Malformed::Whitespace,
            _ => Malformed::Syntax,
        }
    }

    fn expect(&mut self, byte: u8) -> Result<(), Malformed> {
        if self.peek() != Some(byte) {
            return Err(self.unexpected());
        }
        self.at += 1;
        Ok(())
    }

    fn value(&mut self, depth: usize) -> Result<Value, Malformed> {
        match self.peek() {
            Some(b'{') => self.object(depth + 1),
            Some(b'[') => self.array(depth + 1),
            Some(b'"') => self.string().map(Value::Str),
            Some(b'-' | b'+' | b'.' | b'0'..=b'9') => self.number().map(Value::Int),
            Some(b't') => self.literal("true", Value::Bool(true)),
            Some(b'f') => self.literal("false", Value::Bool(false)),
            Some(b'n') => self.literal("null", Value::Null),
            _ => Err(self.unexpected()),
        }
    }

    fn literal(&mut self, word: &str, value: Value) -> Result<Value, Malformed> {
        if !self.bytes[self.at..].starts_with(word.as_bytes()) {
            return Err(Malformed::Syntax);
        }
        self.at += word.len();
        Ok(value)
    }

    fn number(&mut self) -> Result<i64, Malformed> {
        let negative = self.peek() == Some(b'-');
        if negative {
            self.at += 1;
        }
        let start = self.at;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.at += 1;
        }
        let digits = &self.bytes[start..self.at];
        let leading_zero = digits.first() == Some(&b'0') && (digits.len() > 1 || negative);
        if digits.is_empty() || leading_zero || matches!(self.peek(), Some(b'.' | b'e' | b'E')) {
            return Err(Malformed::Number);
        }
        let magnitude = digits
            .iter()
            .try_fold(0u64, |n, digit| n.checked_mul(10)?.checked_add(u64::from(digit - b'0')))
            .ok_or(Malformed::Range)?;
        if magnitude > MAX_JSON_INT {
            return Err(Malformed::Range);
        }
        let magnitude = magnitude as i64;
        Ok(if negative { -magnitude } else { magnitude })
    }

    fn string(&mut self) -> Result<String, Malformed> {
        self.expect(b'"')?;
        let mut out = Vec::new();
        loop {
            let byte = self.peek().ok_or(Malformed::Syntax)?;
            self.at += 1;
            match byte {
                b'"' => break,
                b'\\' => out.push(self.escape()?),
                0x00..=0x1f => return Err(Malformed::Syntax),
                _ => out.push(byte),
            }
        }
        String::from_utf8(out).map_err(|_| Malformed::Utf8)
    }

    fn escape(&mut self) -> Result<u8, Malformed> {
        let byte = self.peek().ok_or(Malformed::Syntax)?;
        self.at += 1;
        Ok(match byte {
            b'"' => b'"',
            b'\\' => b'\\',
            b'b' => 0x08,
            b'f' => 0x0c,
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'u' => {
                let code = match self.bytes.get(self.at..self.at + 4) {
                    Some(&[b'0', b'0', high @ (b'0' | b'1'), low @ (b'0'..=b'9' | b'a'..=b'f')]) => ((high - b'0') << 4) | hex_digit(low),
                    _ => return Err(Malformed::Escape),
                };
                if matches!(code, 0x08 | 0x09 | 0x0a | 0x0c | 0x0d) {
                    return Err(Malformed::Escape);
                }
                self.at += 4;
                code
            }
            _ => return Err(Malformed::Escape),
        })
    }

    fn object(&mut self, depth: usize) -> Result<Value, Malformed> {
        if depth > MAX_DEPTH {
            return Err(Malformed::Depth);
        }
        self.expect(b'{')?;
        let mut entries = Vec::new();
        if self.peek() == Some(b'}') {
            self.at += 1;
            return Ok(Value::Object(entries));
        }
        let mut seen = HashSet::new();
        loop {
            let key = self.string()?;
            if !seen.insert(key.clone()) {
                return Err(Malformed::DuplicateKey);
            }
            self.expect(b':')?;
            entries.push((key, self.value(depth)?));
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    return Ok(Value::Object(entries));
                }
                _ => return Err(self.unexpected()),
            }
        }
    }

    fn array(&mut self, depth: usize) -> Result<Value, Malformed> {
        if depth > MAX_DEPTH {
            return Err(Malformed::Depth);
        }
        self.expect(b'[')?;
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.at += 1;
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.value(depth)?);
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    return Ok(Value::Array(items));
                }
                _ => return Err(self.unexpected()),
            }
        }
    }
}

fn hex_digit(digit: u8) -> u8 {
    match digit {
        b'0'..=b'9' => digit - b'0',
        _ => digit - b'a' + 10,
    }
}

/// A key of a layout: `optional` is the `?` of SPEC §15.2.1, absent when it has nothing.
#[derive(Clone, Copy)]
pub struct Key {
    pub name: &'static str,
    pub optional: bool,
    pub may_be_empty: bool,
}

impl Key {
    pub const fn required(name: &'static str) -> Key {
        Key { name, optional: false, may_be_empty: true }
    }

    pub const fn optional(name: &'static str) -> Key {
        Key { name, optional: true, may_be_empty: false }
    }

    /// A key that a layout merging several forms leaves out of some and requires in others,
    /// where it may hold an empty value: the form's reader checks it.
    pub const fn by_form(name: &'static str) -> Key {
        Key { name, optional: true, may_be_empty: true }
    }
}

/// The extension map's key, last in every layout that lists it (SPEC §15.5.2).
pub const EXT: Key = Key::optional("ext");

fn is_empty(value: &Value) -> bool {
    match value {
        Value::Str(text) => text.is_empty(),
        Value::Array(items) => items.is_empty(),
        Value::Object(entries) => entries.is_empty(),
        _ => false,
    }
}

/// The values of an object read against its layout, in layout order: refused for a key the
/// layout does not list, a key out of order or twice, a required key missing, and a `?` key that
/// holds `""`, `[]` or `{}` (SPEC §15 notation, backlog 37.45 (a)). Each value still goes through
/// the accessor of its form, which refuses `null`.
pub fn object<'a, const N: usize>(value: &'a Value, layout: &[Key; N]) -> Result<[Option<&'a Value>; N], Malformed> {
    let Value::Object(entries) = value else {
        return Err(Malformed::Type);
    };
    let mut found = [None; N];
    let mut next = 0;
    for (name, value) in entries {
        let index = layout.iter().position(|key| key.name == name).ok_or(Malformed::UnknownKey)?;
        if index < next {
            return Err(Malformed::KeyOrder);
        }
        if !layout[index].may_be_empty && is_empty(value) {
            return Err(Malformed::Empty);
        }
        found[index] = Some(value);
        next = index + 1;
    }
    if layout.iter().zip(&found).any(|(key, value)| !key.optional && value.is_none()) {
        return Err(Malformed::MissingKey);
    }
    Ok(found)
}

pub fn present(value: Option<&Value>) -> Result<&Value, Malformed> {
    value.ok_or(Malformed::MissingKey)
}

pub fn string(value: &Value) -> Result<&str, Malformed> {
    match value {
        Value::Str(text) => Ok(text),
        _ => Err(Malformed::Type),
    }
}

pub fn boolean(value: &Value) -> Result<bool, Malformed> {
    match value {
        Value::Bool(b) => Ok(*b),
        _ => Err(Malformed::Type),
    }
}

/// A key whose one value is `true` (`"removed":true?`).
pub fn only_true(value: &Value) -> Result<(), Malformed> {
    match value {
        Value::Bool(true) => Ok(()),
        _ => Err(Malformed::Type),
    }
}

pub fn one_of<'a>(value: &'a Value, choices: &[&str]) -> Result<&'a str, Malformed> {
    let text = string(value)?;
    choices.contains(&text).then_some(text).ok_or(Malformed::Form)
}

pub fn array(value: &Value) -> Result<&[Value], Malformed> {
    match value {
        Value::Array(items) => Ok(items),
        _ => Err(Malformed::Type),
    }
}

/// An integer of the notation: plain decimal, no sign, within its range and [`MAX_JSON_INT`].
pub fn uint(value: &Value, range: RangeInclusive<u64>) -> Result<u64, Malformed> {
    let Value::Int(n) = value else {
        return Err(Malformed::Type);
    };
    u64::try_from(*n).ok().filter(|n| range.contains(n) && *n <= MAX_JSON_INT).ok_or(Malformed::Range)
}

pub fn uint_value(n: u64, range: RangeInclusive<u64>) -> Result<Value, Malformed> {
    if !range.contains(&n) || n > MAX_JSON_INT {
        return Err(Malformed::Range);
    }
    Ok(Value::Int(n as i64))
}

/// A money amount in hundredths, a `-` allowed before a non-zero one (SPEC §15.2.1, backlog
/// 0.133); `-0` never reaches here, [`read`] refuses it.
pub fn amount(value: &Value) -> Result<i64, Malformed> {
    match value {
        Value::Int(n) if n.unsigned_abs() <= MAX_AMOUNT_CENTS.unsigned_abs() => Ok(*n),
        Value::Int(_) => Err(Malformed::Range),
        _ => Err(Malformed::Type),
    }
}

pub fn amount_value(cents: i64) -> Result<Value, Malformed> {
    amount(&Value::Int(cents)).map(Value::Int)
}

/// An exchange rate: the string Rust's `f64` `Display` writes, passing `is_valid_rate`.
pub fn rate(value: &Value) -> Result<f64, Malformed> {
    let text = string(value)?;
    let rate: f64 = text.parse().map_err(|_| Malformed::Form)?;
    if rate.to_string() != text {
        return Err(Malformed::Form);
    }
    if !shared::is_valid_rate(rate) {
        return Err(Malformed::Range);
    }
    Ok(rate)
}

pub fn rate_value(rate: f64) -> Result<Value, Malformed> {
    if !shared::is_valid_rate(rate) {
        return Err(Malformed::Range);
    }
    Ok(Value::Str(rate.to_string()))
}

/// A UUID in the 36-character lower-case hyphenated form, never nil.
pub fn id(value: &Value) -> Result<Uuid, Malformed> {
    shared::entity::entity_id(string(value)?).ok_or(Malformed::Form)
}

pub fn id_value(id: Uuid) -> Result<Value, Malformed> {
    if id.is_nil() {
        return Err(Malformed::Form);
    }
    Ok(Value::Str(id.hyphenated().to_string()))
}

/// Canonical `b64url`, of `len` bytes when the layout fixes a size.
pub fn b64url(value: &Value, len: Option<usize>) -> Result<Vec<u8>, Malformed> {
    let bytes = URL_SAFE_NO_PAD.decode(string(value)?).map_err(|_| Malformed::Form)?;
    if len.is_some_and(|len| len != bytes.len()) {
        return Err(Malformed::Form);
    }
    Ok(bytes)
}

pub fn b64url_value(bytes: &[u8]) -> Value {
    Value::Str(URL_SAFE_NO_PAD.encode(bytes))
}

/// Canonical `b64`, the one form `rotatedFrom` takes.
pub fn b64(value: &Value) -> Result<Vec<u8>, Malformed> {
    STANDARD.decode(string(value)?).map_err(|_| Malformed::Form)
}

pub fn b64_value(bytes: &[u8]) -> Value {
    Value::Str(STANDARD.encode(bytes))
}

/// `YYYY-MM-DD`, as `Date` writes it.
pub fn date(value: &Value) -> Result<Date, Malformed> {
    let text = string(value)?;
    Date::parse_ymd(text).filter(|date| text.len() == 10 && date.to_string() == text).ok_or(Malformed::Form)
}

/// An object keyed by ids: its keys strictly ascending by their bytes (SPEC §15.2.1).
pub fn keyed(value: &Value) -> Result<&[(String, Value)], Malformed> {
    let Value::Object(entries) = value else {
        return Err(Malformed::Type);
    };
    if !entries.windows(2).all(|pair| pair[0].0.as_bytes() < pair[1].0.as_bytes()) {
        return Err(Malformed::Order);
    }
    Ok(entries)
}

/// A list ordered by each item's key, no key twice (SPEC §15 notation and §15.2.1).
pub fn strictly_ascending<T, K: Ord>(items: &[T], key: impl Fn(&T) -> K) -> Result<(), Malformed> {
    if items.windows(2).all(|pair| key(&pair[0]) < key(&pair[1])) {
        Ok(())
    } else {
        Err(Malformed::Order)
    }
}

/// One entry of the extension map (SPEC §15.5.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtEntry {
    pub ty: u16,
    pub flags: u8,
    pub value: Vec<u8>,
}

const EXT_ENTRY: [Key; 3] = [Key::required("type"), Key::required("flags"), Key::required("value")];
const EXT_HEADER_LEN: usize = 7;

fn checked(entries: &[ExtEntry]) -> Result<(), Malformed> {
    if entries.iter().any(|entry| entry.ty == 0 || entry.flags > 2) {
        return Err(Malformed::Range);
    }
    strictly_ascending(entries, |entry| entry.ty)
}

/// The binary form, `ext` in `field(ext)`: nothing when the map is empty.
pub fn ext_bytes(entries: &[ExtEntry]) -> Result<Vec<u8>, Malformed> {
    checked(entries)?;
    let mut out = Vec::new();
    for entry in entries {
        let len = u32::try_from(entry.value.len()).map_err(|_| Malformed::Range)?;
        out.extend_from_slice(&entry.ty.to_be_bytes());
        out.push(entry.flags);
        out.extend_from_slice(&len.to_be_bytes());
        out.extend_from_slice(&entry.value);
    }
    Ok(out)
}

pub fn read_ext_bytes(mut bytes: &[u8]) -> Result<Vec<ExtEntry>, Malformed> {
    let mut entries = Vec::new();
    while !bytes.is_empty() {
        let header = bytes.get(..EXT_HEADER_LEN).ok_or(Malformed::Truncated)?;
        let len = u32::from_be_bytes([header[3], header[4], header[5], header[6]]);
        let end = usize::try_from(len).ok().and_then(|len| len.checked_add(EXT_HEADER_LEN)).ok_or(Malformed::Truncated)?;
        let value = bytes.get(EXT_HEADER_LEN..end).ok_or(Malformed::Truncated)?;
        entries.push(ExtEntry { ty: u16::from_be_bytes([header[0], header[1]]), flags: header[2], value: value.to_vec() });
        bytes = &bytes[end..];
    }
    checked(&entries)?;
    Ok(entries)
}

/// The JSON form, `None` when the map is empty: the key is then absent.
pub fn ext_value(entries: &[ExtEntry]) -> Result<Option<Value>, Malformed> {
    checked(entries)?;
    if entries.is_empty() {
        return Ok(None);
    }
    let entry = |entry: &ExtEntry| {
        Value::Object(vec![
            ("type".to_string(), Value::Int(entry.ty.into())),
            ("flags".to_string(), Value::Int(entry.flags.into())),
            ("value".to_string(), b64url_value(&entry.value)),
        ])
    };
    Ok(Some(Value::Array(entries.iter().map(entry).collect())))
}

pub fn read_ext(value: &Value) -> Result<Vec<ExtEntry>, Malformed> {
    let items = array(value)?;
    if items.is_empty() {
        return Err(Malformed::Empty);
    }
    let entries = items
        .iter()
        .map(|item| {
            let [ty, flags, value] = object(item, &EXT_ENTRY)?;
            Ok(ExtEntry {
                ty: u16::try_from(uint(present(ty)?, U16S)?).map_err(|_| Malformed::Range)?,
                flags: u8::try_from(uint(present(flags)?, 0..=2)?).map_err(|_| Malformed::Range)?,
                value: b64url(present(value)?, None)?,
            })
        })
        .collect::<Result<Vec<_>, Malformed>>()?;
    checked(&entries)?;
    Ok(entries)
}

/// What the entries a reader does not understand do to the unit that carries them (SPEC
/// §15.5.2): flags 0 is skipped. In a row payload (§15.2.1) see [`group_effect`]; anywhere else
/// `read_only` makes the project read-only (the account's blobs for an account's structure) and
/// `hidden` the structure unreadable. Both come with "update the app".
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub struct Effect {
    pub read_only: bool,
    pub hidden: bool,
}

pub fn effect(entries: &[ExtEntry], understood: impl Fn(u16) -> bool) -> Effect {
    entries.iter().filter(|entry| !understood(entry.ty)).fold(Effect::default(), |effect, entry| Effect {
        read_only: effect.read_only || entry.flags == 1,
        hidden: effect.hidden || entry.flags == 2,
    })
}

/// The effect on one group of a row payload (SPEC §15.2.1): the row's top-level `ext` reaches
/// every group of the row, so the whole row (backlog 37.41), the group's own `ext` that group
/// alone. A row whose `money` group is hidden counts in no balance.
pub fn group_effect(row: &[ExtEntry], group: &[ExtEntry], understood: impl Fn(u16) -> bool) -> Effect {
    let (row, group) = (effect(row, &understood), effect(group, &understood));
    Effect { read_only: row.read_only || group.read_only, hidden: row.hidden || group.hidden }
}

#[cfg(test)]
#[path = "v2_json_tests.rs"]
mod tests;
