// Shared strict JSON reader for CLI assertions; refuses malformed syntax
// and trailing tokens instead of substring matching. No external crates.
#![allow(dead_code)]
use std::collections::BTreeMap;
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}
impl Json {
    pub fn parse(text: &str) -> Self {
        let mut p = Parser {
            text: text.as_bytes(),
            at: 0,
        };
        let value = p.value();
        p.trivia();
        assert_eq!(p.at, p.text.len(), "trailing non-whitespace JSON data");
        value
    }
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Self::Object(m) => m.get(key),
            _ => None,
        }
    }
    pub fn array(&self, key: &str) -> &[Json] {
        self.get(key)
            .unwrap_or_else(|| panic!("missing array {key}"))
            .array_plain()
    }
    pub fn array_plain(&self) -> &[Json] {
        match self {
            Self::Array(a) => a,
            _ => panic!("expected JSON array"),
        }
    }
    pub fn string(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }
    pub fn number_at(&self, key: &str) -> Option<f64> {
        self.get(key).and_then(Self::number_opt)
    }
    pub fn number_opt(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(n.parse().unwrap()),
            _ => None,
        }
    }
    pub fn number(&self) -> f64 {
        match self {
            Self::Number(n) => n.parse().unwrap(),
            _ => panic!("expected number"),
        }
    }
    pub fn boolean(&self, key: &str) -> bool {
        match self.get(key) {
            Some(Self::Bool(value)) => *value,
            _ => panic!("{key} is missing or not a boolean"),
        }
    }
}
struct Parser<'a> {
    text: &'a [u8],
    at: usize,
}
impl Parser<'_> {
    fn trivia(&mut self) {
        while self.text.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
    }
    fn value(&mut self) -> Json {
        self.trivia();
        match self
            .text
            .get(self.at)
            .copied()
            .expect("unexpected end of JSON")
        {
            b'{' => self.object(),
            b'[' => self.array(),
            b'"' => Json::String(self.quoted()),
            b't' => {
                self.word(b"true");
                Json::Bool(true)
            }
            b'f' => {
                self.word(b"false");
                Json::Bool(false)
            }
            b'n' => {
                self.word(b"null");
                Json::Null
            }
            b'-' | b'0'..=b'9' => self.number(),
            k => panic!("unexpected JSON token {:?}", k as char),
        }
    }
    fn word(&mut self, word: &[u8]) {
        assert!(
            self.text[self.at..].starts_with(word),
            "invalid JSON literal"
        );
        self.at += word.len();
    }
    fn number(&mut self) -> Json {
        let start = self.at;
        let digit = |text: &[u8], at: usize| text.get(at).is_some_and(u8::is_ascii_digit);
        if self.text.get(self.at) == Some(&b'-') {
            self.at += 1;
        }
        if self.text.get(self.at) == Some(&b'0') {
            self.at += 1;
        } else {
            assert!(
                self.text
                    .get(self.at)
                    .is_some_and(|c| matches!(c, b'1'..=b'9'))
            );
            while digit(self.text, self.at) {
                self.at += 1;
            }
        }
        if self.text.get(self.at) == Some(&b'.') {
            self.at += 1;
            assert!(digit(self.text, self.at), "JSON fraction requires a digit");
            while digit(self.text, self.at) {
                self.at += 1;
            }
        }
        if matches!(self.text.get(self.at), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.text.get(self.at), Some(b'+' | b'-')) {
                self.at += 1;
            }
            assert!(digit(self.text, self.at), "JSON exponent requires a digit");
            while digit(self.text, self.at) {
                self.at += 1;
            }
        }
        let raw = std::str::from_utf8(&self.text[start..self.at]).unwrap();
        raw.parse::<f64>()
            .unwrap_or_else(|_| panic!("invalid JSON number {raw}"));
        Json::Number(raw.to_string())
    }
    fn quoted(&mut self) -> String {
        assert_eq!(self.text[self.at], b'"');
        self.at += 1;
        let mut out = Vec::new();
        loop {
            let c = self.text[self.at];
            self.at += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let e = self.text[self.at];
                    self.at += 1;
                    match e {
                        b'"' | b'\\' | b'/' => out.push(e),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'u' => {
                            let cp = self.hex_quad();
                            assert!(!(0xDC00..0xE000).contains(&cp), "unpaired JSON surrogate");
                            out.extend_from_slice(
                                char::from_u32(cp).unwrap().to_string().as_bytes(),
                            );
                        }
                        _ => panic!("invalid JSON escape"),
                    }
                }
                0..=0x1f => panic!("control byte in JSON string"),
                _ => out.push(c),
            }
        }
        String::from_utf8(out).unwrap()
    }
    fn hex_quad(&mut self) -> u32 {
        let hex = std::str::from_utf8(&self.text[self.at..self.at + 4]).unwrap();
        assert!(hex.bytes().all(|b| b.is_ascii_hexdigit()));
        self.at += 4;
        u32::from_str_radix(hex, 16).unwrap()
    }
    fn array(&mut self) -> Json {
        self.at += 1;
        let mut out = Vec::new();
        self.trivia();
        if self.text.get(self.at) == Some(&b']') {
            self.at += 1;
            return Json::Array(out);
        }
        loop {
            out.push(self.value());
            self.trivia();
            let b = self.text[self.at];
            self.at += 1;
            if b == b']' {
                break;
            }
            assert_eq!(b, b',', "missing JSON comma");
        }
        Json::Array(out)
    }
    fn object(&mut self) -> Json {
        self.at += 1;
        let mut out = BTreeMap::new();
        self.trivia();
        if self.text.get(self.at) == Some(&b'}') {
            self.at += 1;
            return Json::Object(out);
        }
        loop {
            self.trivia();
            let key = self.quoted();
            self.trivia();
            assert_eq!(self.text[self.at], b':');
            self.at += 1;
            let value = self.value();
            assert!(out.insert(key, value).is_none(), "duplicate JSON key");
            self.trivia();
            let b = self.text[self.at];
            self.at += 1;
            if b == b'}' {
                break;
            }
            assert_eq!(b, b',', "missing JSON object comma");
        }
        Json::Object(out)
    }
}
