//! A minimal JSON writer for `--format json` (spec/11 rule 6).
//!
//! The workspace has no serde (CLAUDE.md rule 2), and the CLI only ever
//! writes JSON, never reads it, so a string escaper and a few helpers
//! cover everything.

use std::fmt::Write as _;

/// The text as a JSON string literal, quotes included (RFC 8259 section 7).
pub(crate) fn string(text: &str) -> String {
    let mut out = String::with_capacity(text.len().checked_add(2).unwrap_or(text.len()));
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                // Writing to a String cannot fail.
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// An optional string: the literal, or null.
pub(crate) fn optional(text: Option<&str>) -> String {
    text.map_or_else(|| "null".to_owned(), string)
}

/// An array of strings.
pub(crate) fn strings<'a>(items: impl IntoIterator<Item = &'a str>) -> String {
    let items: Vec<String> = items.into_iter().map(string).collect();
    format!("[{}]", items.join(","))
}

/// An object from (key, already-encoded value) pairs, in order.
pub(crate) fn object(fields: &[(&str, String)]) -> String {
    let fields: Vec<String> = fields
        .iter()
        .map(|(key, value)| format!("{}:{value}", string(key)))
        .collect();
    format!("{{{}}}", fields.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes() {
        assert_eq!(string("plain"), r#""plain""#);
        assert_eq!(string(r#"a"b\c"#), r#""a\"b\\c""#);
        assert_eq!(string("\n\r\t"), r#""\n\r\t""#);
        let control = format!("\"{}u0001\"", '\\');
        assert_eq!(string("\u{1}"), control);
        // The first character that needs no escape.
        assert_eq!(string(" "), "\" \"");
        assert_eq!(string("µg/dL"), "\"µg/dL\"");
    }

    #[test]
    fn composites() {
        assert_eq!(optional(None), "null");
        assert_eq!(optional(Some("x")), r#""x""#);
        assert_eq!(strings(["a", "b"]), r#"["a","b"]"#);
        assert_eq!(strings([]), "[]");
        assert_eq!(
            object(&[("k", string("v")), ("n", "null".to_owned())]),
            r#"{"k":"v","n":null}"#
        );
    }
}
