/// HTML input preprocessing: normalize CRLF/CR and replace null code points.
#[derive(Debug, Clone)]
pub(crate) struct InputStream {
    chars: Vec<char>,
    position: usize,
}

impl InputStream {
    pub fn new(source: &str) -> Self {
        let mut chars = Vec::with_capacity(source.chars().count());
        let mut input = source.chars().peekable();
        while let Some(ch) = input.next() {
            match ch {
                '\r' => {
                    if input.peek() == Some(&'\n') { input.next(); }
                    chars.push('\n');
                }
                '\0' => chars.push('\u{fffd}'),
                other => chars.push(other),
            }
        }
        Self { chars, position: 0 }
    }

    pub fn position(&self) -> usize { self.position }
    pub fn len(&self) -> usize { self.chars.len() }
    pub fn is_eof(&self) -> bool { self.position >= self.chars.len() }
    pub fn peek(&self) -> Option<char> { self.chars.get(self.position).copied() }
    pub fn peek_n(&self, offset: usize) -> Option<char> { self.chars.get(self.position + offset).copied() }\n    pub fn peek_n_from(&self, position: usize) -> Option<char> { self.chars.get(position).copied() }\n    pub fn move_to(&mut self, position: usize) { self.position = position.min(self.chars.len()); }
    pub fn starts_with_ascii_case_insensitive(&self, value: &str) -> bool {
        let mut chars = value.chars();
        for (offset, expected) in chars.by_ref().enumerate() {
            let Some(actual) = self.peek_n(offset) else { return false; };
            if !actual.eq_ignore_ascii_case(&expected) { return false; }
        }
        true
    }
    pub fn consume(&mut self, count: usize) { self.position = (self.position + count).min(self.chars.len()); }
    pub fn slice(&self, start: usize, end: usize) -> String {
        self.chars[start.min(self.chars.len())..end.min(self.chars.len())].iter().collect()
    }
    pub fn consume_while(&mut self, mut predicate: impl FnMut(char) -> bool) -> String {
        let start = self.position;
        while let Some(ch) = self.peek() {
            if !predicate(ch) { break; }
            self.consume(1);
        }
        self.slice(start, self.position)
    }
}
