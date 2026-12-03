//! WebScript: a JavaScript interpreter implemented from first principles in Rust.
//! This initial milestone supports literals, arithmetic, comparisons, and variables.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Value { Number(f64), String(String), Boolean(bool), Null }

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Number(n) if n.fract() == 0.0 => write!(f, "{}", *n as i64),
            Value::Number(n) => write!(f, "{n}"),
            Value::String(s) => f.write_str(s),
            Value::Boolean(b) => write!(f, "{b}"),
            Value::Null => f.write_str("null"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Number(f64), String(String), Name(String),
    Let, Const, True, False, Null,
    Plus, Minus, Star, Slash, Percent, Equal, EqualEqual, Bang, BangEqual,
    Less, LessEqual, Greater, GreaterEqual, LeftParen, RightParen, Semicolon, Eof,
}
#[derive(Debug, Clone)]
struct Token { kind: Kind, line: usize, column: usize }

#[derive(Debug, Clone)]
pub struct EngineError(pub String);
impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.0) }
}
impl std::error::Error for EngineError {}

struct Lexer { chars: Vec<char>, pos: usize, line: usize, col: usize }
impl Lexer {
    fn new(s: &str) -> Self { Self { chars: s.chars().collect(), pos: 0, line: 1, col: 1 } }
    fn peek(&self) -> char { self.chars.get(self.pos).copied().unwrap_or('\0') }
    fn next(&mut self) -> char {
        let c = self.peek(); self.pos += 1;
        if c == '\n' { self.line += 1; self.col = 1; } else { self.col += 1; }
        c
    }
    fn take(&mut self, c: char) -> bool { if self.peek() == c { self.next(); true } else { false } }
    fn scan(mut self) -> Result<Vec<Token>, EngineError> {
        let mut out = Vec::new();
        while self.pos < self.chars.len() {
            let line = self.line; let column = self.col; let c = self.next();
            let kind = match c {
                ' ' | '\r' | '\t' | '\n' => continue,
                '(' => Kind::LeftParen, ')' => Kind::RightParen, ';' => Kind::Semicolon,
                '+' => Kind::Plus, '-' => Kind::Minus, '*' => Kind::Star, '/' => Kind::Slash, '%' => Kind::Percent,
                '!' => if self.take('=') { Kind::BangEqual } else { Kind::Bang },
                '=' => if self.take('=') { Kind::EqualEqual } else { Kind::Equal },
                '<' => if self.take('=') { Kind::LessEqual } else { Kind::Less },
                '>' => if self.take('=') { Kind::GreaterEqual } else { Kind::Greater },
                '"' | '\'' => {
                    let mut value = String::new();
                    while self.peek() != c && self.peek() != '\0' {
                        let ch = self.next();
                        if ch == '\\' {
                            let escaped = self.next();
                            value.push(match escaped { 'n' => '\n', 'r' => '\r', 't' => '\t', other => other });
                        } else { value.push(ch); }
                    }
                    if self.peek() == '\0' { return Err(EngineError(format!("Unterminated string at {line}:{column}"))); }
                    self.next(); Kind::String(value)
                }
                d if d.is_ascii_digit() => {
                    let start = self.pos - 1;
                    while self.peek().is_ascii_digit() { self.next(); }
                    if self.peek() == '.' && self.chars.get(self.pos + 1).is_some_and(|x| x.is_ascii_digit()) {
                        self.next(); while self.peek().is_ascii_digit() { self.next(); }
                    }
                    let n: String = self.chars[start..self.pos].iter().collect();
                    Kind::Number(n.parse().map_err(|_| EngineError(format!("Invalid number at {line}:{column}")))?)
                }
                a if a.is_ascii_alphabetic() || a == '_' || a == '$' => {
                    let start = self.pos - 1;
                    while self.peek().is_ascii_alphanumeric() || self.peek() == '_' || self.peek() == '$' { self.next(); }
                    match self.chars[start..self.pos].iter().collect::<String>().as_str() {
                        "let" => Kind::Let, "const" => Kind::Const, "true" => Kind::True,
                        "false" => Kind::False, "null" => Kind::Null, name => Kind::Name(name.into()),
                    }
                }
                _ => return Err(EngineError(format!("Unexpected character '{c}' at {line}:{column}"))),
            };
            out.push(Token { kind, line, column });
        }
        out.push(Token { kind: Kind::Eof, line: self.line, column: self.col });
        Ok(out)
    }
}

struct Parser { tokens: Vec<Token>, pos: usize, vars: HashMap<String, Value> }
impl Parser {
    fn new(tokens: Vec<Token>) -> Self { Self { tokens, pos: 0, vars: HashMap::new() } }
    fn peek(&self) -> &Kind { &self.tokens[self.pos].kind }
    fn advance(&mut self) -> Kind { let k = self.tokens[self.pos].kind.clone(); if k != Kind::Eof { self.pos += 1; } k }
    fn eat(&mut self, k: &Kind) -> bool { if std::mem::discriminant(self.peek()) == std::mem::discriminant(k) { self.advance(); true } else { false } }
    fn parse(mut self) -> Result<Value, EngineError> {
        let mut last = Value::Null;
        while self.peek() != &Kind::Eof {
            if self.eat(&Kind::Let) || self.eat(&Kind::Const) {
                let name = match self.advance() { Kind::Name(n) => n, _ => return self.fail("Expected variable name") };
                if !self.eat(&Kind::Equal) { return self.fail("Expected '=' after variable name"); }
                let value = self.expression(0)?;
                self.vars.insert(name, value.clone()); last = value;
            } else { last = self.expression(0)?; }
            self.eat(&Kind::Semicolon);
        }
        Ok(last)
    }
    fn fail<T>(&self, message: &str) -> Result<T, EngineError> {
        let t = &self.tokens[self.pos]; Err(EngineError(format!("{message} at {}:{}", t.line, t.column)))
    }
    fn expression(&mut self, min_bp: u8) -> Result<Value, EngineError> {
        let token = self.advance();
        let mut lhs = match token {
            Kind::Number(n) => Value::Number(n), Kind::String(s) => Value::String(s),
            Kind::True => Value::Boolean(true), Kind::False => Value::Boolean(false), Kind::Null => Value::Null,
            Kind::Name(n) => self.vars.get(&n).cloned().ok_or_else(|| EngineError(format!("ReferenceError: {n} is not defined")))?,
            Kind::Minus => match self.expression(7)? { Value::Number(n) => Value::Number(-n), _ => return self.fail("Unary '-' requires a number") },
            Kind::Plus => self.expression(7)?,
            Kind::Bang => Value::Boolean(!truthy(&self.expression(7)?)),
            Kind::LeftParen => { let v = self.expression(0)?; if !self.eat(&Kind::RightParen) { return self.fail("Expected ')'"); } v },
            _ => return self.fail("Expected expression"),
        };
        loop {
            let (left_bp, right_bp) = match self.peek() {
                Kind::EqualEqual | Kind::BangEqual => (1, 2),
                Kind::Less | Kind::LessEqual | Kind::Greater | Kind::GreaterEqual => (3, 4),
                Kind::Plus | Kind::Minus => (5, 6),
                Kind::Star | Kind::Slash | Kind::Percent => (7, 8),
                _ => break,
            };
            if left_bp < min_bp { break; }
            let op = self.advance();
            let rhs = self.expression(right_bp)?;
            lhs = apply(lhs, op, rhs)?;
        }
        Ok(lhs)
    }
}

fn truthy(v: &Value) -> bool {
    match v { Value::Null => false, Value::Boolean(b) => *b, Value::Number(n) => *n != 0.0 && !n.is_nan(), Value::String(s) => !s.is_empty() }
}
fn as_number(v: &Value) -> Result<f64, EngineError> {
    if let Value::Number(n) = v { Ok(*n) } else { Err(EngineError("TypeError: expected a number".into())) }
}
fn apply(a: Value, op: Kind, b: Value) -> Result<Value, EngineError> {
    use Kind::*;
    Ok(match op {
        Plus => match (a, b) {
            (Value::String(x), y) => Value::String(x + &y.to_string()),
            (x, Value::String(y)) => Value::String(x.to_string() + &y),
            (x, y) => Value::Number(as_number(&x)? + as_number(&y)?),
        },
        Minus => Value::Number(as_number(&a)? - as_number(&b)?),
        Star => Value::Number(as_number(&a)? * as_number(&b)?),
        Slash => Value::Number(as_number(&a)? / as_number(&b)?),
        Percent => Value::Number(as_number(&a)? % as_number(&b)?),
        EqualEqual => Value::Boolean(a == b), BangEqual => Value::Boolean(a != b),
        Less => Value::Boolean(as_number(&a)? < as_number(&b)?),
        LessEqual => Value::Boolean(as_number(&a)? <= as_number(&b)?),
        Greater => Value::Boolean(as_number(&a)? > as_number(&b)?),
        GreaterEqual => Value::Boolean(as_number(&a)? >= as_number(&b)?),
        _ => return Err(EngineError("Unsupported operator".into())),
    })
}

/// Execute source code and return the final expression/declaration value.
pub fn run(source: &str) -> Result<Value, EngineError> {
    Parser::new(Lexer::new(source).scan()?).parse()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn arithmetic_precedence() { assert_eq!(run("2 + 3 * 4").unwrap(), Value::Number(14.0)); }
    #[test] fn variables() { assert_eq!(run("let base = 6; base * 7").unwrap(), Value::Number(42.0)); }
    #[test] fn strings() { assert_eq!(run("'web' + 'script'").unwrap(), Value::String("webscript".into())); }
    #[test] fn comparisons() { assert_eq!(run("4 >= 3").unwrap(), Value::Boolean(true)); }
}
