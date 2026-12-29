//! The slice of `JSON.stringify` semantics PÆGR needs, without a JSON library.
//!
//! Payloads arrive already serialized by `JSON.stringify`, so each top-level value is kept as
//! its raw token text (byte-identical by construction). Only the fields the core writes itself
//! are escaped here, with the exact rules of ECMA-262 `QuoteJSONString`.
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, PartialEq, Eq)]
pub struct Error(pub &'static str);

/// `JSON.stringify(s)` for a Rust string.
pub fn quote(s: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\u{8}' => o.push_str("\\b"),
            '\u{c}' => o.push_str("\\f"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                o.push_str("\\u00");
                o.push(HEX[(c as usize) >> 4] as char);
                o.push(HEX[(c as usize) & 15] as char);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Decimal text of an unsigned integer (no `core::fmt`, keeps the wasm small).
pub fn uint(mut n: u32) -> String {
    let mut b = [0u8; 10];
    let mut i = b.len();
    loop { i -= 1; b[i] = b'0' + (n % 10) as u8; n /= 10; if n == 0 { break; } }
    String::from(core::str::from_utf8(&b[i..]).unwrap_or("0"))
}

/// Is this raw key token (`"123"`) a canonical array index? JS orders those first, ascending.
fn index_of(raw_key: &str) -> Option<u64> {
    let d = raw_key.strip_prefix('"')?.strip_suffix('"')?;
    if d.is_empty() || d.len() > 10 || !d.bytes().all(|b| b.is_ascii_digit()) || (d.len() > 1 && d.starts_with('0')) {
        return None;
    }
    let v: u64 = d.bytes().fold(0, |a, b| a * 10 + (b - b'0') as u64);
    if v < 4_294_967_295 { Some(v) } else { None }
}

/// JS property assignment `o[k] = v` on an ordinary object: replace in place or append,
/// keeping integer-index keys first in ascending order.
pub fn set(fields: &mut Vec<(String, String)>, k: String, v: String) {
    if let Some(f) = fields.iter_mut().find(|f| f.0 == k) { f.1 = v; return; }
    match index_of(&k) {
        Some(ix) => {
            let pos = fields.iter().position(|f| index_of(&f.0).map_or(true, |j| j > ix)).unwrap_or(fields.len());
            fields.insert(pos, (k, v));
        }
        None => fields.push((k, v)),
    }
}

pub fn object(fields: &[(String, String)]) -> String {
    let mut o = String::from("{");
    for (i, (k, v)) in fields.iter().enumerate() {
        if i > 0 { o.push(','); }
        o.push_str(k); o.push(':'); o.push_str(v);
    }
    o.push('}');
    o
}

/// Split compact JSON object text (as `JSON.stringify` writes it) into raw `(key, value)` tokens.
pub fn top_level(s: &str) -> Result<Vec<(String, String)>, Error> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    if b.first() != Some(&b'{') || b.last() != Some(&b'}') { return Err(Error("not an object")); }
    let mut i = 1;
    if b.len() == 2 { return Ok(out); }
    loop {
        let ks = i;
        i = skip_string(b, i)?;
        let key = &s[ks..i];
        if b.get(i) != Some(&b':') { return Err(Error("expected :")); }
        i += 1;
        let vs = i;
        i = skip_value(b, i)?;
        out.push((String::from(key), String::from(&s[vs..i])));
        match b.get(i) {
            Some(b',') => i += 1,
            Some(b'}') if i == b.len() - 1 => return Ok(out),
            _ => return Err(Error("expected , or }")),
        }
    }
}

fn skip_string(b: &[u8], mut i: usize) -> Result<usize, Error> {
    if b.get(i) != Some(&b'"') { return Err(Error("expected string")); }
    i += 1;
    while i < b.len() {
        match b[i] { b'\\' => i += 2, b'"' => return Ok(i + 1), _ => i += 1 }
    }
    Err(Error("unterminated string"))
}

fn skip_value(b: &[u8], mut i: usize) -> Result<usize, Error> {
    match b.get(i) {
        Some(b'"') => skip_string(b, i),
        Some(b'{') | Some(b'[') => {
            let mut depth = 0usize;
            while i < b.len() {
                match b[i] {
                    b'"' => { i = skip_string(b, i)?; continue; }
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => { depth -= 1; if depth == 0 { return Ok(i + 1); } }
                    _ => {}
                }
                i += 1;
            }
            Err(Error("unbalanced"))
        }
        Some(_) => {
            while i < b.len() && !matches!(b[i], b',' | b'}') { i += 1; }
            Ok(i)
        }
        None => Err(Error("expected value")),
    }
}

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn quoting() {
        assert_eq!(quote("a\"b\\c\n\u{1}\u{7f}\u{2028}æ"), "\"a\\\"b\\\\c\\n\\u0001\u{7f}\u{2028}æ\"");
        assert_eq!(uint(0), "0"); assert_eq!(uint(4294967295), "4294967295");
    }
    #[test]
    fn split_and_order() {
        let mut f = top_level(r#"{"2":"d","b":{"x":[1,"}\"]"]},"a":-1e-7}"#).unwrap();
        assert_eq!(f.len(), 3);
        set(&mut f, quote("1"), "true".into());
        set(&mut f, quote("10"), "0".into());
        set(&mut f, quote("01"), "1".into());
        set(&mut f, quote("a"), "null".into());
        assert_eq!(object(&f), r#"{"1":true,"2":"d","10":0,"b":{"x":[1,"}\"]"]},"a":null,"01":1}"#);
        assert!(top_level("[]").is_err());
        assert_eq!(top_level("{}").unwrap().len(), 0);
    }
}
