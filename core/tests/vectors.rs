//! Byte-identity with paegr.js: tests/vectors.json is produced by running the real
//! paegr.js 0.1.0 and 0.3.0 in node (tests/gen-vectors.mjs). Tiny field reader, no deps.
use paegr_core::{json, Chain};

/// Read a top-level string field `"k":"..."` from compact-or-pretty JSON text and unescape it.
fn field<'a>(obj: &'a str, k: &str) -> Option<String> {
    let pat = format!("\"{}\": ", k);
    let i = obj.find(&pat)? + pat.len();
    let rest = &obj[i..];
    if rest.starts_with("null") { return None; }
    let b = rest.as_bytes(); let mut j = 1; let mut o = String::new();
    while b[j] != b'"' {
        if b[j] == b'\\' {
            j += 1;
            match b[j] { b'n' => o.push('\n'), b't' => o.push('\t'), b'r' => o.push('\r'), b'b' => o.push('\u{8}'), b'f' => o.push('\u{c}'),
                b'u' => { let c = u32::from_str_radix(&rest[j + 1..j + 5], 16).unwrap(); o.push(char::from_u32(c).unwrap()); j += 4; }
                c => o.push(c as char) }
            j += 1;
        } else { let ch = rest[j..].chars().next().unwrap(); o.push(ch); j += ch.len_utf8(); }
    }
    Some(o)
}
fn array<'a>(obj: &'a str, k: &str) -> Vec<&'a str> {
    // elements of "k": [ ... ] where each element sits on its own line block; split on depth-1 commas
    let pat = format!("\"{}\": [", k);
    let i = obj.find(&pat).unwrap() + pat.len();
    let b = obj.as_bytes(); let (mut d, mut j, mut st, mut out, mut instr) = (1, i, i, Vec::new(), false);
    while d > 0 {
        let c = b[j];
        if instr { if c == b'\\' { j += 1 } else if c == b'"' { instr = false } }
        else { match c { b'"' => instr = true, b'[' | b'{' => d += 1, b']' | b'}' => { d -= 1; if d == 0 { out.push(obj[st..j].trim()); } }, b',' if d == 1 => { out.push(obj[st..j].trim()); st = j + 1; }, _ => {} } }
        j += 1;
    }
    out.into_iter().filter(|s| !s.is_empty()).collect()
}

#[test]
fn byte_identical_to_paegr_js() {
    let v = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/vectors.json")).unwrap();
    let cases = array(&v, "cases");
    assert_eq!(cases.len(), 4);
    let mut total = 0;
    for c in cases {
        let t = field(c, "t").unwrap();
        let space = if field(c, "version").unwrap() == "0.1.0" { None } else { field(c, "space_norm") };
        let mut chain = Chain::new(&field(c, "genesis").unwrap(), space.as_deref());
        let payloads: Vec<String> = array(c, "payloads").into_iter().map(|p| field(&format!("{{\"p\": {}}}", p), "p").unwrap()).collect();
        let receipts = array(c, "receipts");
        assert_eq!(payloads.len(), receipts.len());
        for (p, r) in payloads.iter().zip(receipts) {
            assert_eq!(chain.head(), field(r, "prev").unwrap());
            let got = chain.receipt(&t, p).unwrap();
            assert_eq!(got.hash, field(r, "hash").unwrap(), "hash for payload {p}");
            assert_eq!(got.json, field(r, "json").unwrap(), "json for payload {p}");
            total += 1;
        }
    }
    assert_eq!(total, 40);
    assert_eq!(json::quote("📟"), "\"📟\"");
}
