use crate::{error::EngineError, lexer::token::{Kind, Token}};

pub struct Lexer { chars: Vec<char>, pos: usize, line: usize, col: usize }
impl Lexer {
    pub fn new(source: &str) -> Self { Self { chars: source.chars().collect(), pos: 0, line: 1, col: 1 } }
    fn peek(&self) -> char { self.chars.get(self.pos).copied().unwrap_or('\0') }
    fn next(&mut self) -> char {
        let c = self.peek();
        if self.pos < self.chars.len() { self.pos += 1; }
        if c == '\n' { self.line += 1; self.col = 1; } else { self.col += 1; }
        c
    }
    fn take(&mut self, c: char) -> bool { if self.peek() == c { self.next(); true } else { false } }
    pub(crate) fn scan(mut self) -> Result<Vec<Token>, EngineError> {
        let mut out = Vec::new();
        while self.pos < self.chars.len() {
            let line = self.line; let column = self.col; let c = self.next();
            // Comments are recognized before the slash operator.
            if c == '/' && self.take('/') {
                while self.peek() != '\n' && self.pos < self.chars.len() { self.next(); }
                continue;
            }
            if c == '/' && self.take('*') {
                let mut closed = false;
                while self.pos < self.chars.len() {
                    if self.next() == '*' && self.take('/') { closed = true; break; }
                }
                if !closed { return Err(EngineError(format!("Unterminated block comment at {line}:{column}"))); }
                continue;
            }
            let kind = match c {
                ' '|'\r'|'\t'|'\n' => continue,
                '('=>Kind::LeftParen, ')'=>Kind::RightParen, '{'=>Kind::LeftBrace, '}'=>Kind::RightBrace, ';'=>Kind::Semicolon,
                '+'=>Kind::Plus, '-'=>Kind::Minus, '*'=>Kind::Star, '/'=>Kind::Slash, '%'=>Kind::Percent,
                '!'=>if self.take('='){Kind::BangEqual}else{Kind::Bang},
                '='=>if self.take('='){Kind::EqualEqual}else{Kind::Equal},
                '<'=>if self.take('='){Kind::LessEqual}else{Kind::Less},
                '>'=>if self.take('='){Kind::GreaterEqual}else{Kind::Greater},
                '"'|'\''=>{
                    let mut value=String::new();
                    while self.peek()!=c && self.pos < self.chars.len() {
                        let ch=self.next();
                        if ch=='\n' { return Err(EngineError(format!("Unterminated string at {line}:{column}"))); }
                        if ch=='\\' {
                            if self.pos >= self.chars.len() { return Err(EngineError(format!("Unterminated escape at {line}:{column}"))); }
                            let e=self.next();
                            value.push(match e {'n'=>'\n','r'=>'\r','t'=>'\t','\\'=>'\\','"'=>'"','\''=>'\'',other=>other});
                        } else { value.push(ch); }
                    }
                    if self.pos >= self.chars.len() { return Err(EngineError(format!("Unterminated string at {line}:{column}"))); }
                    self.next(); Kind::String(value)
                }
                d if d.is_ascii_digit()=>{
                    let start=self.pos-1;
                    while self.peek().is_ascii_digit(){self.next();}
                    if self.peek()=='.' && self.chars.get(self.pos+1).is_some_and(|x|x.is_ascii_digit()){
                        self.next(); while self.peek().is_ascii_digit(){self.next();}
                    }
                    if self.peek()=='e'||self.peek()=='E' {
                        let exponent_start=self.pos;
                        self.next();
                        if self.peek()=='+'||self.peek()=='-' { self.next(); }
                        if !self.peek().is_ascii_digit() { return Err(EngineError(format!("Invalid exponent at {line}:{column}"))); }
                        while self.peek().is_ascii_digit(){self.next();}
                        if exponent_start==self.pos { return Err(EngineError(format!("Invalid exponent at {line}:{column}"))); }
                    }
                    let text:String=self.chars[start..self.pos].iter().collect();
                    Kind::Number(text.parse().map_err(|_|EngineError(format!("Invalid number at {line}:{column}")))?)
                }
                a if a.is_alphabetic()||a=='_'||a=='$'=>{
                    let start=self.pos-1;
                    while self.peek().is_alphanumeric()||self.peek()=='_'||self.peek()=='$'{self.next();}
                    match self.chars[start..self.pos].iter().collect::<String>().as_str(){
                        "let"=>Kind::Let,"const"=>Kind::Const,"if"=>Kind::If,"else"=>Kind::Else,"while"=>Kind::While,"break"=>Kind::Break,"continue"=>Kind::Continue,"true"=>Kind::True,
                        "false"=>Kind::False,"null"=>Kind::Null,name=>Kind::Name(name.into()),
                    }
                }
                _=>return Err(EngineError(format!("Unexpected character '{c}' at {line}:{column}"))),
            };
            out.push(Token{kind,line,column});
        }
        out.push(Token{kind:Kind::Eof,line:self.line,column:self.col});
        Ok(out)
    }
}
