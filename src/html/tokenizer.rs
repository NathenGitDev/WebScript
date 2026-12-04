use crate::dom::Attribute;
use crate::error::EngineError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HtmlToken {
    StartTag { name: String, attributes: Vec<Attribute>, self_closing: bool },
    EndTag(String),
    Text(String),
    Comment(String),
    Doctype(String),
}

/// A small, dependency-free HTML tokenizer. This is an initial browser-engine
/// tokenizer, not yet the complete WHATWG tokenization algorithm.
pub struct HtmlTokenizer { input: Vec<char>, position: usize }

impl HtmlTokenizer {
    pub fn new(source: &str) -> Self { Self { input: source.chars().collect(), position: 0 } }

    fn peek(&self) -> char { self.input.get(self.position).copied().unwrap_or('\0') }
    fn starts_with(&self, value: &str) -> bool {
        let chars: Vec<char> = value.chars().collect();
        self.input.get(self.position..self.position + chars.len()).is_some_and(|slice| slice.iter().zip(chars.iter()).all(|(left, right)| left.to_ascii_lowercase() == right.to_ascii_lowercase()))
    }
    fn consume(&mut self, count: usize) { self.position = (self.position + count).min(self.input.len()); }
    fn skip_space(&mut self) { while self.peek().is_ascii_whitespace() { self.consume(1); } }
    fn read_name(&mut self) -> String {
        let start = self.position;
        while !self.peek().is_whitespace() && !matches!(self.peek(), '/' | '>' | '=' | '\0') { self.consume(1); }
        self.input[start..self.position].iter().collect::<String>().to_ascii_lowercase()
    }

    pub(crate) fn tokenize(mut self) -> Result<(Vec<HtmlToken>, Option<String>), EngineError> {
        let mut tokens = Vec::new();
        let mut doctype = None;
        while self.position < self.input.len() {
            if self.starts_with("<!--") {
                self.consume(4);
                let start = self.position;
                while self.position < self.input.len() && !self.starts_with("-->") { self.consume(1); }
                let comment = self.input[start..self.position].iter().collect();
                if self.starts_with("-->") { self.consume(3); }
                tokens.push(HtmlToken::Comment(comment));
            } else if self.starts_with("<!doctype") {
                self.consume(9);
                self.skip_space();
                let start = self.position;
                while self.position < self.input.len() && self.peek() != '>' { self.consume(1); }
                let value = self.input[start..self.position].iter().collect::<String>().trim().to_string();
                if self.peek() == '>' { self.consume(1); }
                doctype = Some(if value.is_empty() { "html".into() } else { value });
            } else if self.starts_with("</") {
                self.consume(2);
                self.skip_space();
                let name = self.read_name();
                while self.position < self.input.len() && self.peek() != '>' { self.consume(1); }
                if self.peek() == '>' { self.consume(1); }
                if !name.is_empty() { tokens.push(HtmlToken::EndTag(name)); }
            } else if self.peek() == '<' && self.input.get(self.position + 1).is_some_and(|c| c.is_ascii_alphabetic()) {
                self.consume(1);
                let name = self.read_name();
                let mut attributes = Vec::new();
                let mut self_closing = false;
                loop {
                    self.skip_space();
                    if self.peek() == '>' { self.consume(1); break; }
                    if self.peek() == '/' && self.input.get(self.position + 1) == Some(&'>') {
                        self.consume(2); self_closing = true; break;
                    }
                    if self.position >= self.input.len() { break; }
                    let attr_name = self.read_name();
                    if attr_name.is_empty() { self.consume(1); continue; }
                    self.skip_space();
                    let value = if self.peek() == '=' {
                        self.consume(1); self.skip_space();
                        let quote = self.peek();
                        if quote == '"' || quote == '\'' {
                            self.consume(1); let start = self.position;
                            while self.position < self.input.len() && self.peek() != quote { self.consume(1); }
                            let raw = self.input[start..self.position].iter().collect::<String>();
                            if self.peek() == quote { self.consume(1); }
                            decode_entities(&raw)
                        } else {
                            let start = self.position;
                            while self.position < self.input.len() && !self.peek().is_whitespace() && self.peek() != '>' { self.consume(1); }
                            decode_entities(&self.input[start..self.position].iter().collect::<String>())
                        }
                    } else { String::new() };
                    if !attributes.iter().any(|a: &Attribute| a.name == attr_name) {
                        attributes.push(Attribute { name: attr_name, value });
                    }
                }
                tokens.push(HtmlToken::StartTag { name, attributes, self_closing });
            } else {
                let start = self.position;
                if self.peek() == '<' { self.consume(1); }
                while self.position < self.input.len() && self.peek() != '<' { self.consume(1); }
                if self.position == start { self.consume(1); }
                let raw = self.input[start..self.position].iter().collect::<String>();
                if !raw.is_empty() { tokens.push(HtmlToken::Text(decode_entities(&raw))); }
            }
        }
        if self.position > self.input.len() { return Err(EngineError("HTML tokenizer advanced beyond input".into())); }
        Ok((tokens, doctype))
    }
}

/// Decode common named references and decimal/hex numeric character references.
pub(crate) fn decode_entities(input: &str) -> String {
    let mut output = String::new();
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '&' { output.push(ch); continue; }
        let mut entity = String::new();
        while let Some(&next) = chars.peek() {
            if next == ';' { chars.next(); break; }
            if entity.len() > 16 || !(next.is_ascii_alphanumeric() || next == '#') { break; }
            entity.push(next); chars.next();
        }
        let decoded = match entity.as_str() {
            "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'),
            "quot" => Some('"'), "apos" => Some('\''), "nbsp" => Some('\u{00a0}'),
            value if value.starts_with("#x") || value.starts_with("#X") => u32::from_str_radix(&value[2..], 16).ok().and_then(char::from_u32),
            value if value.starts_with('#') => value[1..].parse::<u32>().ok().and_then(char::from_u32),
            _ => None,
        };
        if let Some(decoded) = decoded { output.push(decoded); }
        else { output.push('&'); output.push_str(&entity); }
    }
    output
}
