use super::*;
use proptest::prelude::*;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap()).collect()
}

fn str_value(text: &str) -> Value {
    Value::Str(text.to_string())
}

fn read_str(text: &str) -> Result<Value, Malformed> {
    read(text.as_bytes())
}

const PARTICIPANT: [Key; 3] = [Key::required("name"), Key::optional("removed"), EXT];

#[test]
fn the_writer_matches_its_known_answer() {
    let value = Value::Object(vec![
        ("a".into(), Value::Int(-1)),
        ("b".into(), Value::Array(vec![Value::Bool(true), Value::Null, str_value("x"), Value::Bool(false)])),
        ("c".into(), Value::Object(vec![])),
        ("d".into(), Value::Array(vec![])),
        ("e".into(), Value::Int(-(MAX_JSON_INT as i64))),
    ]);
    let written = r#"{"a":-1,"b":[true,null,"x",false],"c":{},"d":[],"e":-9007199254740991}"#;
    assert_eq!(write(&value), written);
    assert_eq!(read_str(written), Ok(value));

    let text = "\"\\/\u{8}\u{c}\n\r\t\u{0}\u{1f}\u{7f}é\u{2028}😀";
    let written = format!("{}{}", r#""\"\\/\b\f\n\r\t\u0000\u001f"#, "\u{7f}é\u{2028}😀\"");
    assert_eq!(write(&str_value(text)), written);
    assert_eq!(serde_json::to_string(text).unwrap(), written);
    assert_eq!(read_str(&written), Ok(str_value(text)));
}

#[test]
fn the_reader_refuses_everything_off_the_writer_form() {
    let refused: &[(&[u8], Malformed)] = &[
        (b" {}", Malformed::Whitespace),
        (b"{} ", Malformed::Whitespace),
        (b"{}\n", Malformed::Whitespace),
        (b"{ }", Malformed::Whitespace),
        (b"[ ]", Malformed::Whitespace),
        (b"{\"a\" :1}", Malformed::Whitespace),
        (b"{\"a\": 1}", Malformed::Whitespace),
        (b"{\"a\":1 }", Malformed::Whitespace),
        (b"[1,\t2]", Malformed::Whitespace),
        (b"{\"a\":1,\"a\":2}", Malformed::DuplicateKey),
        (b"{\"a\":{\"b\":1,\"c\":2,\"b\":3}}", Malformed::DuplicateKey),
        (b"-0", Malformed::Number),
        (b"-00", Malformed::Number),
        (b"-01", Malformed::Number),
        (b"01", Malformed::Number),
        (b"00", Malformed::Number),
        (b"+1", Malformed::Number),
        (b"-", Malformed::Number),
        (b"1.0", Malformed::Number),
        (b"12.5", Malformed::Number),
        (b".5", Malformed::Number),
        (b"1e0", Malformed::Number),
        (b"1E0", Malformed::Number),
        (b"-1.5", Malformed::Number),
        (b"9223372036854775808", Malformed::Range),
        (b"-9223372036854775809", Malformed::Range),
        (b"18446744073709551616", Malformed::Range),
        (b"\"\\/\"", Malformed::Escape),
        (b"\"\\u00e9\"", Malformed::Escape),
        (b"\"\\u001F\"", Malformed::Escape),
        (b"\"\\u0008\"", Malformed::Escape),
        (b"\"\\u0009\"", Malformed::Escape),
        (b"\"\\u000a\"", Malformed::Escape),
        (b"\"\\u000c\"", Malformed::Escape),
        (b"\"\\u000d\"", Malformed::Escape),
        (b"\"\\u0022\"", Malformed::Escape),
        (b"\"\\u005c\"", Malformed::Escape),
        (b"\"\\u0061\"", Malformed::Escape),
        (b"\"\\ud83d\\ude00\"", Malformed::Escape),
        (b"\"\\U0001\"", Malformed::Escape),
        (b"\"\\u00\"", Malformed::Escape),
        (b"\"\\x\"", Malformed::Escape),
        (b"{\"a\":1,\"\\u0061\":2}", Malformed::Escape),
        (b"\"\x01\"", Malformed::Syntax),
        (b"\"a\tb\"", Malformed::Syntax),
        (b"\"\xff\"", Malformed::Utf8),
        (b"\"\xc0\xaf\"", Malformed::Utf8),
        (b"\xef\xbb\xbf{}", Malformed::Syntax),
        (b"", Malformed::Syntax),
        (b"{", Malformed::Syntax),
        (b"\"a", Malformed::Syntax),
        (b"{}x", Malformed::Syntax),
        (b"{},", Malformed::Syntax),
        (b"[1,]", Malformed::Syntax),
        (b"[1]]", Malformed::Syntax),
        (b"{\"a\":1,}", Malformed::Syntax),
        (b"{\"a\"}", Malformed::Syntax),
        (b"{a:1}", Malformed::Syntax),
        (b"'a'", Malformed::Syntax),
        (b"tru", Malformed::Syntax),
        (b"True", Malformed::Syntax),
        (b"nul", Malformed::Syntax),
        (b"NaN", Malformed::Syntax),
        (b"Infinity", Malformed::Syntax),
    ];
    for (input, expected) in refused {
        assert_eq!(read(input), Err(*expected), "{}", String::from_utf8_lossy(input));
    }

    let nested = |depth: usize| format!("{}{}", "[".repeat(depth), "]".repeat(depth));
    assert!(read_str(&nested(MAX_DEPTH)).is_ok());
    assert_eq!(read_str(&nested(MAX_DEPTH + 1)), Err(Malformed::Depth));
    assert_eq!(read_str(&format!("{}{}", r#"{"a":"#.repeat(MAX_DEPTH + 1), "}".repeat(MAX_DEPTH + 1))), Err(Malformed::Depth));
}

#[test]
fn amounts_take_a_sign_before_a_non_zero_value_only() {
    assert_eq!(MAX_AMOUNT_CENTS, shared::to_cents(shared::MAX_AMOUNT));
    for (text, cents) in [("-1", -1), ("0", 0), ("1250", 1250), ("100000000000000", MAX_AMOUNT_CENTS), ("-100000000000000", -MAX_AMOUNT_CENTS)] {
        assert_eq!(read_str(text).and_then(|value| amount(&value)), Ok(cents), "{text}");
        assert_eq!(write(&amount_value(cents).unwrap()), text);
    }
    for text in ["-0", "-00", "-01", "+1", "-", "12.5"] {
        assert_eq!(read_str(text), Err(Malformed::Number), "{text}");
    }
    for text in ["100000000000001", "-100000000000001", "9223372036854775807"] {
        assert_eq!(read_str(text).and_then(|value| amount(&value)), Err(Malformed::Range), "{text}");
    }
    assert_eq!(amount_value(MAX_AMOUNT_CENTS + 1), Err(Malformed::Range));
    assert_eq!(amount(&str_value("1")), Err(Malformed::Type));
    assert_eq!(amount(&Value::Null), Err(Malformed::Type));
}

#[test]
fn rates_are_the_f64_display_string_only() {
    for (text, rate_) in [("12", 12.0), ("0.5", 0.5), ("0.0000001", 1e-7), ("1.0815", 1.0815), ("1000000000", 1e9)] {
        assert_eq!(rate(&str_value(text)), Ok(rate_), "{text}");
        assert_eq!(rate_value(rate_), Ok(str_value(text)));
    }
    for text in ["1.08150", "1.0815e0", "1.0815E0", "+1.0815", "01.0815", "12.0", "1e-7", ".5", "0.50", " 1", "1 ", "", "one"] {
        assert_eq!(rate(&str_value(text)), Err(Malformed::Form), "{text}");
    }
    for text in ["0", "-0", "-1", "1000000001", "inf", "NaN"] {
        assert_eq!(rate(&str_value(text)), Err(Malformed::Range), "{text}");
    }
    assert_eq!(read_str("1.0815"), Err(Malformed::Number));
    assert_eq!(rate(&Value::Int(1)), Err(Malformed::Type));
    for invalid in [0.0, -1.0, f64::NAN, f64::INFINITY, 1e9 + 1.0] {
        assert_eq!(rate_value(invalid), Err(Malformed::Range));
    }
}

#[test]
fn integers_stay_within_the_notation_ranges() {
    let int = |n: i64| Value::Int(n);
    assert_eq!(uint(&int(i32::MAX.into()), EPOCHS), Ok(i32::MAX as u64));
    assert_eq!(uint(&int(1 << 31), EPOCHS), Err(Malformed::Range));
    assert_eq!(uint(&int(0), EPOCHS), Ok(0));
    assert_eq!(uint(&int(-1), EPOCHS), Err(Malformed::Range));
    assert_eq!(uint(&int(0), MEPOCHS), Err(Malformed::Range));
    assert_eq!(uint(&int(0), U16S), Err(Malformed::Range));
    assert_eq!(uint(&int(65_535), U16S), Ok(65_535));
    assert_eq!(uint(&int(65_536), U16S), Err(Malformed::Range));
    assert_eq!(uint(&str_value("1"), U16S), Err(Malformed::Type));
    assert_eq!(uint(&Value::Null, U16S), Err(Malformed::Type));
    assert_eq!(uint_value(1 << 63, REVS), Err(Malformed::Range));
    assert_eq!(uint_value(0, U16S), Err(Malformed::Range));
    assert_eq!(uint_value(2, U16S), Ok(int(2)));
}

#[test]
fn every_json_key_takes_a_range_within_i_json() {
    let int = |n: i64| Value::Int(n);
    let safe = (1i64 << 53) - 1;
    let u32_max = i64::from(u32::MAX);
    assert_eq!(MAX_JSON_INT, 9_007_199_254_740_991);
    let ranges = [
        (TIMES, 0, safe),
        (INTERVALS, 1, u32_max),
        (OCCURRENCES, 0, u32_max),
        (NEXTS, 0, u32_max),
        (TARGET_REVS, 1, safe),
        (SOURCE_REVS, 1, safe),
    ];
    for (range, low, high) in ranges {
        assert_eq!(uint(&int(low), range.clone()), Ok(low as u64), "{range:?}");
        assert_eq!(uint(&int(high), range.clone()), Ok(high as u64), "{range:?}");
        assert_eq!(uint(&int(low - 1), range.clone()), Err(Malformed::Range), "{range:?}");
        assert_eq!(uint(&int(high + 1), range.clone()), Err(Malformed::Range), "{range:?}");
        assert_eq!(uint_value(high as u64 + 1, range.clone()), Err(Malformed::Range), "{range:?}");
        assert_eq!(read_str(&high.to_string()).and_then(|value| uint(&value, range.clone())), Ok(high as u64), "{range:?}");
        assert!(*range.end() <= MAX_JSON_INT, "{range:?}");
    }
    for range in [REVS, MEPOCHS] {
        assert_eq!(uint(&int(safe + 1), range.clone()), Err(Malformed::Range), "{range:?}");
        assert_eq!(uint_value(1 << 53, range.clone()), Err(Malformed::Range), "{range:?}");
        assert_eq!(uint_value(MAX_JSON_INT, range.clone()), Ok(int(safe)), "{range:?}");
    }
}

#[test]
fn ids_base64_and_dates_take_their_one_form() {
    let alice = Uuid::from_u128(0xb);
    assert_eq!(id(&str_value("00000000-0000-0000-0000-00000000000b")), Ok(alice));
    assert_eq!(id_value(alice), Ok(str_value("00000000-0000-0000-0000-00000000000b")));
    for text in [
        "00000000-0000-0000-0000-00000000000B",
        "00000000-0000-0000-0000-000000000000",
        "{00000000-0000-0000-0000-00000000000b}",
        "urn:uuid:00000000-0000-0000-0000-00000000000b",
        "0000000000000000000000000000000b",
    ] {
        assert_eq!(id(&str_value(text)), Err(Malformed::Form), "{text}");
    }
    assert_eq!(id_value(Uuid::nil()), Err(Malformed::Form));
    assert_eq!(id(&Value::Int(11)), Err(Malformed::Type));

    assert_eq!(b64url(&str_value("__4"), Some(2)), Ok(vec![0xff, 0xfe]));
    assert_eq!(b64url(&str_value(""), None), Ok(vec![]));
    for text in ["__4=", "__5", "//4", "_ _4"] {
        assert_eq!(b64url(&str_value(text), None), Err(Malformed::Form), "{text}");
    }
    assert_eq!(b64url(&str_value("__4"), Some(3)), Err(Malformed::Form));
    assert_eq!(b64(&str_value("//4=")), Ok(vec![0xff, 0xfe]));
    for text in ["//4", "//5=", "__4=", "//4=="] {
        assert_eq!(b64(&str_value(text)), Err(Malformed::Form), "{text}");
    }
    assert_eq!(b64url_value(&[0xff, 0xfe]), str_value("__4"));
    assert_eq!(b64_value(&[0xff, 0xfe]), str_value("//4="));

    assert_eq!(date(&str_value("2026-12-08")).map(|d| d.to_string()), Ok("2026-12-08".to_string()));
    for text in ["2026-1-08", "2026-02-30", "26-12-08", "2026-12-08T00:00", "+2026-12-08", " 2026-12-08", "2026/12/08"] {
        assert_eq!(date(&str_value(text)).map(|d| d.to_string()), Err(Malformed::Form), "{text}");
    }
}

#[test]
fn an_object_follows_its_layout() {
    let fields = |text: &str| read_str(text).and_then(|value| object(&value, &PARTICIPANT).map(|found| found.map(|v| v.cloned())));
    assert_eq!(fields(r#"{"name":"A"}"#), Ok([Some(str_value("A")), None, None]));
    assert_eq!(fields(r#"{"name":"A","removed":true}"#), Ok([Some(str_value("A")), Some(Value::Bool(true)), None]));
    assert_eq!(fields(r#"{"removed":true,"name":"A"}"#), Err(Malformed::KeyOrder));
    assert_eq!(fields(r#"{"removed":true}"#), Err(Malformed::MissingKey));
    assert_eq!(fields(r#"{"name":"A","eid":"00000000-0000-0000-0000-00000000000b"}"#), Err(Malformed::UnknownKey));
    assert_eq!(fields(r#"{"name":"A","ext":[{"type":1,"flags":0,"value":""}],"removed":true}"#), Err(Malformed::KeyOrder));
    assert_eq!(fields(r#"["A"]"#), Err(Malformed::Type));

    let value = read_str(r#"{"name":null,"removed":false}"#).unwrap();
    let [name, removed, _] = object(&value, &PARTICIPANT).unwrap();
    assert_eq!(string(present(name).unwrap()), Err(Malformed::Type));
    assert_eq!(only_true(present(removed).unwrap()), Err(Malformed::Type));

    let no_ext = [Key::required("name")];
    let value = read_str(r#"{"name":"A","ext":[{"type":1,"flags":0,"value":""}]}"#).unwrap();
    assert_eq!(object(&value, &no_ext).map(|_| ()), Err(Malformed::UnknownKey));

    let status = str_value("closed");
    assert_eq!(one_of(&status, &["ongoing", "closed", "archived"]), Ok("closed"));
    assert_eq!(one_of(&str_value("Closed"), &["ongoing", "closed", "archived"]), Err(Malformed::Form));
    assert_eq!(boolean(&Value::Bool(false)), Ok(false));
    assert_eq!(boolean(&Value::Int(0)), Err(Malformed::Type));
    assert_eq!(array(&Value::Null), Err(Malformed::Type));
}

#[test]
fn a_present_optional_key_never_holds_an_empty_value() {
    let layout = [Key::required("name"), Key::optional("note")];
    let fields = |text: &str| read_str(text).and_then(|value| object(&value, &layout).map(|_| ()));
    assert_eq!(fields(r#"{"name":"","note":"x"}"#), Ok(()));
    assert_eq!(fields(r#"{"name":[],"note":{"a":1}}"#), Ok(()));
    for empty in [r#""""#, "[]", "{}"] {
        assert_eq!(fields(&format!(r#"{{"name":"A","note":{empty}}}"#)), Err(Malformed::Empty), "{empty}");
    }
    assert_eq!(fields(r#"{"name":"A","note":0}"#), Ok(()));
    assert_eq!(fields(r#"{"name":"A","note":false}"#), Ok(()));
}

#[test]
fn lists_and_keyed_objects_are_strictly_ascending() {
    let keyed_of = |text: &str| read_str(text).and_then(|value| keyed(&value).map(<[(String, Value)]>::len));
    assert_eq!(keyed_of(r#"{"00000000-0000-0000-0000-00000000000a":2,"00000000-0000-0000-0000-00000000000b":3}"#), Ok(2));
    assert_eq!(keyed_of(r#"{"00000000-0000-0000-0000-00000000000b":2,"00000000-0000-0000-0000-00000000000a":3}"#), Err(Malformed::Order));
    assert_eq!(keyed_of(r#"{"Z":1,"a":1}"#), Ok(2));
    assert_eq!(keyed_of(r#"{"a":1,"Z":1}"#), Err(Malformed::Order));

    let pids = |ids: &[u128]| ids.iter().map(|&n| Uuid::from_u128(n)).collect::<Vec<_>>();
    let by_bytes = |id: &Uuid| *id.as_bytes();
    assert_eq!(strictly_ascending(&pids(&[0xa, 0xb]), by_bytes), Ok(()));
    assert_eq!(strictly_ascending(&pids(&[0xb, 0xa]), by_bytes), Err(Malformed::Order));
    assert_eq!(strictly_ascending(&pids(&[0xb, 0xb]), by_bytes), Err(Malformed::Order));
    assert_eq!(strictly_ascending(&pids(&[0xff, 0x100]), by_bytes), Ok(()));
}

#[test]
fn padding_is_exactly_pad_json() {
    let alice = r#"{"name":"Alice"}"#;
    let padded = shared::pad_json(alice.to_string());
    assert_eq!(padded.len(), 256);
    assert_eq!(read_padded(padded.as_bytes()), read_str(alice));
    assert_eq!(write_padded(&read_str(alice).unwrap()), padded);
    assert_eq!(read(padded.as_bytes()), Err(Malformed::Whitespace));
    for len in [alice.len(), 255, 257, 512] {
        let other = format!("{alice:<len$}");
        assert_eq!(read_padded(other.as_bytes()), Err(Malformed::Padding), "{len}");
    }

    let exact = format!(r#"{{"name":"{}"}}"#, "a".repeat(256 - 11));
    assert_eq!(exact.len(), 256);
    assert_eq!(read_padded(exact.as_bytes()), read_str(&exact));
    let over = format!(r#"{{"name":"{}"}}"#, "a".repeat(257 - 11));
    assert_eq!(read_padded(shared::pad_json(over.clone()).as_bytes()), read_str(&over));
    assert_eq!(read_padded(format!("{over:<1024}").as_bytes()), Err(Malformed::Padding));

    assert_eq!(read_padded(format!("{:<256}", r#"{"name": "Alice"}"#).as_bytes()), Err(Malformed::Whitespace));
    assert_eq!(read_padded(format!("{:<256}", "{}\t").as_bytes()), Err(Malformed::Whitespace));
    assert_eq!(read_padded(" ".repeat(256).as_bytes()), Err(Malformed::Syntax));
    assert_eq!(read_padded(format!("{:<256}", r#""Alice""#).as_bytes()), Ok(str_value("Alice")));
}

#[test]
fn the_writer_escapes_exactly_the_rfc_8785_set() {
    let samples = (0..=0x2ffu32).chain([0x7ff, 0x800, 0x2028, 0x2029, 0xd7ff, 0xe000, 0xfeff, 0xfffd, 0xffff, 0x1_0000, 0x1_f600, 0x10_ffff]);
    for c in samples.filter_map(char::from_u32) {
        let expected = match c {
            '"' => r#"\""#.to_string(),
            '\\' => r"\\".to_string(),
            '\u{8}' => r"\b".to_string(),
            '\u{c}' => r"\f".to_string(),
            '\n' => r"\n".to_string(),
            '\r' => r"\r".to_string(),
            '\t' => r"\t".to_string(),
            c if (c as u32) < 0x20 => format!(r"\u{:04x}", c as u32),
            c => c.to_string(),
        };
        let written = write(&Value::Str(c.to_string()));
        assert_eq!(written, format!("\"{expected}\""), "U+{:04X}", c as u32);
        assert_eq!(serde_json::to_string(&c.to_string()).unwrap(), written, "U+{:04X}", c as u32);
        assert_eq!(read_str(&written), Ok(Value::Str(c.to_string())), "U+{:04X}", c as u32);
    }

    for byte in 0u8..=0x7f {
        let text = format!(r#""\{}""#, byte as char);
        let accepted = matches!(byte, b'"' | b'\\' | b'b' | b'f' | b'n' | b'r' | b't');
        assert_eq!(read_str(&text).is_ok(), accepted, "{text:?}");
    }
    for code in 0..=0xffffu32 {
        let written_form = code < 0x20 && !matches!(code, 0x08 | 0x09 | 0x0a | 0x0c | 0x0d);
        let lower = format!(r#""\u{code:04x}""#);
        for text in [lower.clone(), format!(r#""\u{code:04X}""#)] {
            if written_form && text == lower {
                assert!(read_str(&text).is_ok(), "{text}");
            } else {
                assert_eq!(read_str(&text), Err(Malformed::Escape), "{text}");
            }
        }
    }
}

#[test]
fn no_integer_leaves_the_i_json_range() {
    assert_eq!(read_str("9007199254740991"), Ok(Value::Int(9_007_199_254_740_991)));
    assert_eq!(read_str("-9007199254740991"), Ok(Value::Int(-9_007_199_254_740_991)));
    for text in ["9007199254740992", "-9007199254740992", "9223372036854775807", "-9223372036854775808"] {
        assert_eq!(read_str(text), Err(Malformed::Range), "{text}");
        assert_eq!(read_str(&format!("[{text}]")), Err(Malformed::Range), "{text}");
    }
}

fn entry(ty: u16, flags: u8, value: &[u8]) -> ExtEntry {
    ExtEntry { ty, flags, value: value.to_vec() }
}

fn ext_of(json: &str) -> Result<Vec<ExtEntry>, Malformed> {
    read_str(json).and_then(|value| read_ext(&value))
}

#[test]
fn the_extension_map_matches_its_known_answer() {
    let vectors = [
        (entry(1, 0, &[]), "00010000000000", r#"[{"type":1,"flags":0,"value":""}]"#, Effect::default()),
        (entry(1, 1, &[0xff, 0xfe]), "00010100000002fffe", r#"[{"type":1,"flags":1,"value":"__4"}]"#, Effect { read_only: true, hidden: false }),
        (entry(1, 2, &[]), "00010200000000", r#"[{"type":1,"flags":2,"value":""}]"#, Effect { read_only: false, hidden: true }),
    ];
    for (entry, binary, json, expected) in vectors {
        let entries = vec![entry];
        assert_eq!(hex(&ext_bytes(&entries).unwrap()), binary);
        assert_eq!(write(&ext_value(&entries).unwrap().unwrap()), json);
        assert_eq!(read_ext_bytes(&unhex(binary)).as_ref(), Ok(&entries));
        assert_eq!(ext_of(json).as_ref(), Ok(&entries));
        assert_eq!(effect(&entries, |_| false), expected, "{json}");
    }

    let two = vec![entry(1, 0, &[]), entry(2, 1, &[0xff, 0xfe])];
    assert_eq!(hex(&ext_bytes(&two).unwrap()), "0001000000000000020100000002fffe");
    assert_eq!(effect(&two, |_| false), Effect { read_only: true, hidden: false });

    assert_eq!(ext_bytes(&[]), Ok(vec![]));
    assert_eq!(read_ext_bytes(&[]), Ok(vec![]));
    assert_eq!(ext_value(&[]), Ok(None));

    let alice = r#"{"name":"Alice","ext":[{"type":1,"flags":1,"value":"__4"}]}"#;
    let value = read_str(alice).unwrap();
    let [_, _, ext] = object(&value, &PARTICIPANT).unwrap();
    let entries = read_ext(present(ext).unwrap()).unwrap();
    assert_eq!(effect(&entries, |_| false), Effect { read_only: true, hidden: false });
    assert_eq!(write(&value), alice);
}

#[test]
fn extension_maps_refused() {
    let binary: [(&str, Malformed); 8] = [
        ("00000000000000", Malformed::Range),
        ("0002000000000000010000000000", Malformed::Order),
        ("0001000000000000010000000000", Malformed::Order),
        ("00010300000000", Malformed::Range),
        ("00010000000001", Malformed::Truncated),
        ("000100000000", Malformed::Truncated),
        ("00", Malformed::Truncated),
        ("0001000000000000", Malformed::Truncated),
    ];
    for (bytes, expected) in binary {
        assert_eq!(read_ext_bytes(&unhex(bytes)), Err(expected), "{bytes}");
    }

    let json: [(&str, Malformed); 13] = [
        (r#"[{"type":0,"flags":0,"value":""}]"#, Malformed::Range),
        (r#"[{"type":2,"flags":0,"value":""},{"type":1,"flags":0,"value":""}]"#, Malformed::Order),
        (r#"[{"type":1,"flags":0,"value":""},{"type":1,"flags":0,"value":""}]"#, Malformed::Order),
        (r#"[{"type":1,"flags":3,"value":""}]"#, Malformed::Range),
        (r#"[{"type":65536,"flags":0,"value":""}]"#, Malformed::Range),
        (r#"[]"#, Malformed::Empty),
        (r#"[{"flags":0,"type":1,"value":""}]"#, Malformed::KeyOrder),
        (r#"[{"type":1,"flags":0}]"#, Malformed::MissingKey),
        (r#"[{"type":1,"flags":0,"value":"","ext":[]}]"#, Malformed::UnknownKey),
        (r#"[{"type":1,"flags":0,"value":"__4="}]"#, Malformed::Form),
        (r#"[{"type":1,"flags":0,"value":"//4"}]"#, Malformed::Form),
        (r#"[{"type":"1","flags":0,"value":""}]"#, Malformed::Type),
        (r#"[{"type":1,"flags":0,"value":null}]"#, Malformed::Type),
    ];
    for (text, expected) in json {
        assert_eq!(ext_of(text), Err(expected), "{text}");
    }
    assert_eq!(read_ext(&Value::Object(vec![])), Err(Malformed::Type));

    for entries in [vec![entry(0, 0, &[])], vec![entry(1, 3, &[])], vec![entry(2, 0, &[]), entry(1, 0, &[])], vec![entry(1, 0, &[]), entry(1, 1, &[])]] {
        assert!(ext_bytes(&entries).is_err(), "{entries:?}");
        assert!(ext_value(&entries).is_err(), "{entries:?}");
    }
}

#[test]
fn an_understood_entry_has_no_effect() {
    let entries = vec![entry(1, 1, &[]), entry(2, 2, &[]), entry(3, 0, &[])];
    assert_eq!(effect(&entries, |ty| ty <= 2), Effect::default());
    assert_eq!(effect(&entries, |ty| ty == 1), Effect { read_only: false, hidden: true });
    assert_eq!(effect(&entries, |ty| ty == 2), Effect { read_only: true, hidden: false });
    assert_eq!(effect(&entries, |_| false), Effect { read_only: true, hidden: true });
}

#[test]
fn a_row_top_level_entry_reaches_every_group_of_the_row() {
    let none = Vec::new();
    let skipped = vec![entry(1, 0, &[])];
    let critical = vec![entry(1, 1, &[])];
    let must = vec![entry(1, 2, &[])];
    let unknown = |_| false;
    let read_only = Effect { read_only: true, hidden: false };
    let hidden = Effect { read_only: false, hidden: true };
    assert_eq!(group_effect(&none, &none, unknown), Effect::default());
    assert_eq!(group_effect(&skipped, &none, unknown), Effect::default());
    assert_eq!(group_effect(&critical, &none, unknown), read_only);
    assert_eq!(group_effect(&must, &none, unknown), hidden);
    assert_eq!(group_effect(&none, &critical, unknown), read_only);
    assert_eq!(group_effect(&none, &must, unknown), hidden);
    assert_eq!(group_effect(&critical, &must, unknown), Effect { read_only: true, hidden: true });
    assert_eq!(group_effect(&must, &critical, |ty| ty == 1), Effect::default());

    let alice = r#"{"name":"Alice","ext":[{"type":1,"flags":2,"value":""}]}"#;
    let value = read_str(alice).unwrap();
    let [_, _, ext] = object(&value, &PARTICIPANT).unwrap();
    let row = read_ext(present(ext).unwrap()).unwrap();
    assert_eq!(group_effect(&row, &[], unknown), hidden);
    assert_eq!(write(&value), alice);
}

fn arb_value() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        (-(MAX_JSON_INT as i64)..=MAX_JSON_INT as i64).prop_map(Value::Int),
        (-MAX_AMOUNT_CENTS..=MAX_AMOUNT_CENTS).prop_map(Value::Int),
        any::<String>().prop_map(Value::Str),
        "[\\x00-\\x7f]{0,8}".prop_map(Value::Str),
    ];
    leaf.prop_recursive(4, 48, 6, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..6).prop_map(Value::Array),
            prop::collection::vec((any::<String>(), inner), 0..6).prop_map(|entries| {
                let mut seen = HashSet::new();
                Value::Object(entries.into_iter().filter(|(key, _)| seen.insert(key.clone())).collect())
            }),
        ]
    })
}

fn sorted(value: &Value) -> serde_json::Value {
    match value {
        Value::Null => serde_json::Value::Null,
        Value::Bool(b) => serde_json::Value::Bool(*b),
        Value::Int(n) => serde_json::Value::from(*n),
        Value::Str(text) => serde_json::Value::String(text.clone()),
        Value::Array(items) => serde_json::Value::Array(items.iter().map(sorted).collect()),
        Value::Object(entries) => {
            let mut entries: Vec<_> = entries.iter().collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            serde_json::Value::Object(entries.into_iter().map(|(key, value)| (key.clone(), sorted(value))).collect())
        }
    }
}

fn sort_keys(value: &Value) -> Value {
    match value {
        Value::Array(items) => Value::Array(items.iter().map(sort_keys).collect()),
        Value::Object(entries) => {
            let mut entries: Vec<_> = entries.iter().map(|(key, value)| (key.clone(), sort_keys(value))).collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Object(entries)
        }
        other => other.clone(),
    }
}

const MUTATION_BYTES: &[u8] = b" \t\n\r0123456789-+.eE\\\"u,:{}[]tfnalx/\x01\x7f\xc3\xa9\xff";

fn mutated(mut bytes: Vec<u8>, edits: &[(usize, u8, usize)], byte_of: impl Fn(usize) -> u8) -> Vec<u8> {
    for &(at, op, pick) in edits {
        let byte = byte_of(pick);
        match op {
            0 => bytes.insert(at % (bytes.len() + 1), byte),
            1 if !bytes.is_empty() => {
                bytes.remove(at % bytes.len());
            }
            _ if !bytes.is_empty() => {
                let at = at % bytes.len();
                bytes[at] = byte;
            }
            _ => bytes.push(byte),
        }
    }
    bytes
}

fn arb_ext() -> impl Strategy<Value = Vec<ExtEntry>> {
    prop::collection::btree_map(1..=u16::MAX, (0..=2u8, prop::collection::vec(any::<u8>(), 0..12)), 0..5)
        .prop_map(|map| map.into_iter().map(|(ty, (flags, value))| ExtEntry { ty, flags, value }).collect())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2048))]

    #[test]
    fn a_written_value_reads_back(value in arb_value()) {
        let written = write(&value);
        prop_assert_eq!(read(written.as_bytes()), Ok(value.clone()));
        prop_assert_eq!(read_padded(write_padded(&value).as_bytes()), Ok(value));
    }

    #[test]
    fn only_the_pad_json_length_reads(value in arb_value(), delta in prop_oneof![Just(0i64), -600..600i64]) {
        let written = write(&value);
        let exact = (shared::pad_json(written.clone()).len() - written.len()) as i64;
        let padded = format!("{written}{}", " ".repeat((exact + delta).max(0) as usize));
        let expected = if padded == shared::pad_json(written) { Ok(value) } else { Err(Malformed::Padding) };
        prop_assert_eq!(read_padded(padded.as_bytes()), expected);
    }

    #[test]
    fn the_writer_is_serde_json_compact_with_sorted_keys(value in arb_value()) {
        prop_assert_eq!(write(&sort_keys(&value)), serde_json::to_string(&sorted(&value)).unwrap());
        let pretty = serde_json::to_string_pretty(&sorted(&value)).unwrap();
        if pretty != write(&sort_keys(&value)) {
            prop_assert!(read(pretty.as_bytes()).is_err());
        }
    }

    #[test]
    fn an_extension_map_reads_back(entries in arb_ext()) {
        let bytes = ext_bytes(&entries).unwrap();
        prop_assert_eq!(read_ext_bytes(&bytes), Ok(entries.clone()));
        match ext_value(&entries).unwrap() {
            None => prop_assert!(entries.is_empty()),
            Some(value) => {
                let read_back = read(write(&value).as_bytes()).unwrap();
                prop_assert_eq!(read_ext(&read_back), Ok(entries));
            }
        }
    }

    #[test]
    fn accepted_extension_bytes_are_canonical(
        entries in arb_ext(),
        edits in prop::collection::vec((any::<usize>(), 0..3u8, any::<usize>()), 0..3),
    ) {
        let bytes = mutated(ext_bytes(&entries).unwrap(), &edits, |pick| pick as u8);
        if let Ok(entries) = read_ext_bytes(&bytes) {
            prop_assert_eq!(ext_bytes(&entries), Ok(bytes));
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4096))]

    #[test]
    fn the_strict_parser_accepts_only_the_writer_bytes(
        value in arb_value(),
        edits in prop::collection::vec((any::<usize>(), 0..3u8, any::<usize>()), 1..4),
    ) {
        let bytes = mutated(write(&value).into_bytes(), &edits, |pick| MUTATION_BYTES[pick % MUTATION_BYTES.len()]);
        if let Ok(parsed) = parse(&bytes) {
            prop_assert_eq!(write(&parsed).into_bytes(), bytes.clone());
        }
        prop_assert_eq!(read(&bytes).is_ok(), parse(&bytes).is_ok());
    }

    #[test]
    fn a_valid_rate_reads_back(rate_ in prop_oneof![any::<f64>(), 1e-12..1e9f64, 0.5..2.0f64]) {
        match rate_value(rate_) {
            Ok(value) => {
                prop_assert_eq!(rate(&value), Ok(rate_));
                let read_back = read(write(&value).as_bytes()).unwrap();
                prop_assert_eq!(rate(&read_back), Ok(rate_));
            }
            Err(refused) => {
                prop_assert_eq!(refused, Malformed::Range);
                prop_assert!(!shared::is_valid_rate(rate_));
            }
        }
    }
}
