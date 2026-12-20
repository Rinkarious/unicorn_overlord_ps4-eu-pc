// Tiny JSON value/parser/serializer (objects, arrays, strings, numbers, bool, null).
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

impl Json {
    pub fn str(s: &str) -> Json { Json::Str(s.to_string()) }
    pub fn get(&self, key: &str) -> Option<&Json> {
        if let Json::Obj(m) = self { m.get(key) } else { None }
    }
    pub fn as_str(&self) -> Option<&str> {
        if let Json::Str(s) = self { Some(s) } else { None }
    }
    pub fn stringify(&self) -> String {
        let mut s = String::new();
        self.write(&mut s);
        s
    }
    fn write(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Num(n) => {
                if n.fract() == 0.0 { out.push_str(&format!("{}", *n as i64)); }
                else { out.push_str(&format!("{}", n)); }
            }
            Json::Str(s) => write_str(out, s),
            Json::Arr(a) => {
                out.push('[');
                for (i, v) in a.iter().enumerate() { if i > 0 { out.push(','); } v.write(out); }
                out.push(']');
            }
            Json::Obj(m) => {
                out.push('{');
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 { out.push(','); }
                    write_str(out, k); out.push(':'); v.write(out);
                }
                out.push('}');
            }
        }
    }
}

pub fn write_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

const MAX_DEPTH: usize = 32;

pub fn parse(text: &str) -> Result<Json, String> {
    let b: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    let v = value(&b, &mut i, 0)?;
    skip(&b, &mut i);
    if i != b.len() { return Err("trailing data".into()); }
    Ok(v)
}

fn skip(b: &[char], i: &mut usize) { while *i < b.len() && b[*i].is_whitespace() { *i += 1; } }
fn value(b: &[char], i: &mut usize, depth: usize) -> Result<Json, String> {
    if depth > MAX_DEPTH { return Err("nesting too deep".into()); }
    skip(b, i);
    if *i >= b.len() { return Err("unexpected end".into()); }
    match b[*i] {
        '{' => object(b, i, depth + 1),
        '[' => array(b, i, depth + 1),
        '"' => Ok(Json::Str(string(b, i)?)),
        't' if b[*i..].starts_with(&['t','r','u','e']) => { *i += 4; Ok(Json::Bool(true)) }
        'f' if b[*i..].starts_with(&['f','a','l','s','e']) => { *i += 5; Ok(Json::Bool(false)) }
        'n' if b[*i..].starts_with(&['n','u','l','l']) => { *i += 4; Ok(Json::Null) }
        c if c == '-' || c.is_ascii_digit() => number(b, i),
        _ => Err(format!("unexpected character at {}", i)),
    }
}
fn object(b: &[char], i: &mut usize, depth: usize) -> Result<Json, String> {
    *i += 1;
    let mut m = BTreeMap::new();
    loop {
        skip(b, i);
        if *i < b.len() && b[*i] == '}' { *i += 1; return Ok(Json::Obj(m)); }
        let k = string(b, i)?;
        skip(b, i);
        if *i >= b.len() || b[*i] != ':' { return Err("expected :".into()); }
        *i += 1;
        let v = value(b, i, depth)?;
        m.insert(k, v);
        skip(b, i);
        if *i < b.len() && b[*i] == ',' { *i += 1; continue; }
        if *i < b.len() && b[*i] == '}' { *i += 1; return Ok(Json::Obj(m)); }
        return Err("expected , or }".into());
    }
}
fn array(b: &[char], i: &mut usize, depth: usize) -> Result<Json, String> {
    *i += 1;
    let mut a = Vec::new();
    loop {
        skip(b, i);
        if *i < b.len() && b[*i] == ']' { *i += 1; return Ok(Json::Arr(a)); }
        a.push(value(b, i, depth)?);
        skip(b, i);
        if *i < b.len() && b[*i] == ',' { *i += 1; continue; }
        if *i < b.len() && b[*i] == ']' { *i += 1; return Ok(Json::Arr(a)); }
        return Err("expected , or ]".into());
    }
}
fn string(b: &[char], i: &mut usize) -> Result<String, String> {
    skip(b, i);
    if *i >= b.len() || b[*i] != '"' { return Err("expected string".into()); }
    *i += 1;
    let mut s = String::new();
    while *i < b.len() {
        let c = b[*i]; *i += 1;
        if c == '"' { return Ok(s); }
        if c == '\\' {
            if *i >= b.len() { return Err("bad escape".into()); }
            let e = b[*i]; *i += 1;
            match e {
                '"' => s.push('"'), '\\' => s.push('\\'), '/' => s.push('/'),
                'b' => s.push('\u{8}'), 'f' => s.push('\u{c}'), 'n' => s.push('\n'), 'r' => s.push('\r'), 't' => s.push('\t'),
                'u' => {
                    if *i + 4 > b.len() { return Err("bad unicode escape".into()); }
                    let hex: String = b[*i..*i+4].iter().collect(); *i += 4;
                    let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad unicode escape")?;
                    s.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                }
                _ => return Err("bad escape".into()),
            }
        } else { s.push(c); }
    }
    Err("unterminated string".into())
}
fn number(b: &[char], i: &mut usize) -> Result<Json, String> {
    let start = *i;
    while *i < b.len() && (b[*i].is_ascii_digit() || b[*i] == '-' || b[*i] == '+' || b[*i] == '.' || b[*i] == 'e' || b[*i] == 'E') { *i += 1; }
    let s: String = b[start..*i].iter().collect();
    s.parse::<f64>().map(Json::Num).map_err(|_| format!("bad number '{}'", s))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let j = parse(r#"{"a":"x\"y","b":[1,true,null],"c":{"k":"v"}}"#).unwrap();
        assert_eq!(j.get("a").unwrap().as_str(), Some("x\"y"));
        assert!(j.stringify().contains("\"c\":{\"k\":\"v\"}"));
    }
    #[test]
    fn depth_limit() {
        let deep = format!("{}{}", "[".repeat(100), "]".repeat(100));
        assert!(parse(&deep).is_err());
        let ok = format!("{}{}", "[".repeat(20), "]".repeat(20));
        assert!(parse(&ok).is_ok());
    }
}
