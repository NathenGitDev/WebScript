use crate::dom::Attribute;
use crate::error::EngineError;
use super::character_reference;
use super::input_stream::InputStream;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HtmlToken {
    StartTag { name: String, attributes: Vec<Attribute>, self_closing: bool },
    EndTag(String),
    Text(String),
    Comment(String),
}

/// Stateful HTML tokenizer with HTML input preprocessing, tag/attribute parsing,
/// comments, doctypes, character references, and RCDATA/RAWTEXT handling.
///
/// This is a standards-oriented implementation step, not yet the complete
/// WHATWG tokenizer state machine (notably script escaped states and the full
/// named character-reference table remain outstanding).
pub struct HtmlTokenizer { input: InputStream }

impl HtmlTokenizer {
    pub fn new(source: &str) -> Self { Self { input: InputStream::new(source) } }

    pub(crate) fn tokenize(mut self) -> Result<(Vec<HtmlToken>, Option<String>), EngineError> {
        let mut tokens = Vec::new();
        let mut doctype = None;
        let mut raw_mode: Option<(String, bool)> = None;

        while !self.input.is_eof() {
            if let Some((tag, rcdata)) = raw_mode.take() {
                if tag == "plaintext" {
                    let text = self.input.consume_while(|_| true);
                    if !text.is_empty() { tokens.push(HtmlToken::Text(text)); }
                    break;
                }
                let close = format!("</{tag}");
                let mut found = None;
                let mut cursor = self.input.position();
                while cursor < self.input.len() {
                    if self.input.starts_with_ascii_case_insensitive_at(cursor, &close) {
                        let after = cursor + close.chars().count();
                        if self.input.char_at(after).is_none_or(|c| c.is_ascii_whitespace() || c == '/' || c == '>') {
                            found = Some(cursor);
                            break;
                        }
                    }
                    cursor += 1;
                }
                let end = found.unwrap_or(self.input.len());
                let raw = self.input.slice(self.input.position(), end);
                self.input.set_position(end);
                let text = if rcdata { character_reference::decode(&raw, false) } else { raw };
                if !text.is_empty() { tokens.push(HtmlToken::Text(text)); }
                if found.is_none() { break; }
                continue;
            }

            if self.input.starts_with_ascii_case_insensitive("<!--") {
                self.input.consume(4);
                let start = self.input.position();
                while !self.input.is_eof() && !self.input.starts_with_ascii_case_insensitive("-->") {
                    self.input.consume(1);
                }
                let comment = self.input.slice(start, self.input.position());
                if self.input.starts_with_ascii_case_insensitive("-->") { self.input.consume(3); }
                tokens.push(HtmlToken::Comment(comment));
            } else if self.input.starts_with_ascii_case_insensitive("<!doctype") {
                self.input.consume(9);
                self.skip_space();
                let name = self.input.consume_while(|c| !c.is_ascii_whitespace() && c != '>');
                self.skip_to_tag_end();
                doctype = Some(if name.is_empty() { "html".to_string() } else { name.to_ascii_lowercase() });
            } else if self.input.starts_with_ascii_case_insensitive("</")
                && self.input.char_at(self.input.position() + 2).is_some_and(|c| c.is_ascii_alphabetic()) {
                self.input.consume(2);
                self.skip_space();
                let name = self.read_tag_name();
                self.skip_to_tag_end();
                if !name.is_empty() { tokens.push(HtmlToken::EndTag(name)); }
            } else if self.input.peek() == Some('<')
                && self.input.char_at(self.input.position() + 1).is_some_and(|c| c.is_ascii_alphabetic()) {
                self.input.consume(1);
                let name = self.read_tag_name();
                let (attributes, self_closing) = self.read_attributes();
                if !self_closing && !is_void(&name) {
                    if matches!(name.as_str(), "title" | "textarea") { raw_mode = Some((name.clone(), true)); }
                    else if matches!(name.as_str(), "style" | "xmp" | "iframe" | "noembed" | "noframes" | "script") {
                        raw_mode = Some((name.clone(), false));
                    } else if name == "plaintext" { raw_mode = Some((name.clone(), false)); }
                }
                tokens.push(HtmlToken::StartTag { name, attributes, self_closing });
            } else if self.input.starts_with_ascii_case_insensitive("<!") || self.input.starts_with_ascii_case_insensitive("<?") {
                // HTML's bogus-comment state handles unknown declarations and processing instructions.
                self.input.consume(2);
                let start = self.input.position();
                while !self.input.is_eof() && self.input.peek() != Some('>') { self.input.consume(1); }
                let comment = self.input.slice(start, self.input.position());
                if self.input.peek() == Some('>') { self.input.consume(1); }
                tokens.push(HtmlToken::Comment(comment));
            } else {
                let start = self.input.position();
                if self.input.peek() == Some('<') { self.input.consume(1); }
                else { self.input.consume_while(|c| c != '<'); }
                let data = self.input.slice(start, self.input.position());
                if !data.is_empty() {
                    let decoded = character_reference::decode(&data, false);
                    if let Some(HtmlToken::Text(previous)) = tokens.last_mut() { previous.push_str(&decoded); }
                    else { tokens.push(HtmlToken::Text(decoded)); }
                }
            }
        }
        Ok((tokens, doctype))
    }

    fn skip_space(&mut self) { self.input.consume_while(|c| matches!(c, '\t' | '\n' | '\x0c' | ' ')); }
    fn read_tag_name(&mut self) -> String {
        self.input.consume_while(|c| !c.is_ascii_whitespace() && !matches!(c, '/' | '>' | '\0')).to_ascii_lowercase()
    }
    fn skip_to_tag_end(&mut self) {
        while !self.input.is_eof() && self.input.peek() != Some('>') { self.input.consume(1); }
        if self.input.peek() == Some('>') { self.input.consume(1); }
    }
    fn read_attributes(&mut self) -> (Vec<Attribute>, bool) {
        let mut attributes = Vec::new();
        let mut self_closing = false;
        loop {
            self.skip_space();
            match self.input.peek() {
                None => break,
                Some('>') => { self.input.consume(1); break; }
                Some('/') if self.input.char_at(self.input.position() + 1) == Some('>') => {
                    self.input.consume(2);
                    self_closing = true;
                    break;
                }
                _ => {}
            }
            let name = self.input.consume_while(|c| !c.is_ascii_whitespace() && !matches!(c, '=' | '>'));
            if name.is_empty() { self.input.consume(1); continue; }
            let name = name.to_ascii_lowercase();
            self.skip_space();
            let value = if self.input.peek() == Some('=') {
                self.input.consume(1);
                self.skip_space();
                match self.input.peek() {
                    Some(quote @ ('"' | '\'')) => {
                        self.input.consume(1);
                        let raw = self.input.consume_while(|c| c != quote);
                        if self.input.peek() == Some(quote) { self.input.consume(1); }
                        character_reference::decode(&raw, true)
                    }
                    Some(_) => {
                        let raw = self.input.consume_while(|c| !c.is_ascii_whitespace() && c != '>');
                        character_reference::decode(&raw, true)
                    }
                    None => String::new(),
                }
            } else { String::new() };
            if !attributes.iter().any(|attribute: &Attribute| attribute.name == name) {
                attributes.push(Attribute { name, value });
            }
        }
        (attributes, self_closing)
    }
}

fn is_void(name: &str) -> bool {
    matches!(name, "area" | "base" | "basefont" | "bgsound" | "link" | "meta" | "hr" | "br" | "wbr" |
        "embed" | "img" | "input" | "keygen" | "param" | "source" | "track" | "col")
}
