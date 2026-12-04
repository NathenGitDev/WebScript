use crate::{error::EngineError, lexer::{Kind, Lexer, Token}, Value};
use super::ast::{Expr, Stmt};

pub(super) struct Parser { tokens: Vec<Token>, pos: usize }
impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self { Self { tokens, pos: 0 } }
    pub fn parse(mut self) -> Result<Vec<Stmt>, EngineError> {
        let mut statements = Vec::new();
        while !self.check(&Kind::Eof) { statements.push(self.statement()?); }
        Ok(statements)
    }
    fn statement(&mut self) -> Result<Stmt, EngineError> {
        if self.eat(&Kind::Let) { return self.declaration(true); }
        if self.eat(&Kind::Const) { return self.declaration(false); }
        if self.eat(&Kind::If) {
            let condition = self.parenthesized_condition()?;
            let then_branch = Box::new(self.statement()?);
            let else_branch = if self.eat(&Kind::Else) { Some(Box::new(self.statement()?)) } else { None };
            return Ok(Stmt::If { condition, then_branch, else_branch });
        }
        if self.eat(&Kind::While) {
            let condition = self.parenthesized_condition()?;
            let body = Box::new(self.statement()?);
            return Ok(Stmt::While { condition, body });
        }
        if self.eat(&Kind::Break) {
            self.eat(&Kind::Semicolon);
            return Ok(Stmt::Break);
        }
        if self.eat(&Kind::Continue) {
            self.eat(&Kind::Semicolon);
            return Ok(Stmt::Continue);
        }
        if self.eat(&Kind::LeftBrace) {
            let mut body = Vec::new();
            while !self.check(&Kind::RightBrace) && !self.check(&Kind::Eof) {
                body.push(self.statement()?);
            }
            if !self.eat(&Kind::RightBrace) { return self.fail("Expected '}' after block"); }
            return Ok(Stmt::Block(body));
        }
        let expr = self.expression(0)?;
        self.eat(&Kind::Semicolon);
        if !self.check(&Kind::Eof) && !self.check(&Kind::RightBrace) && !self.check(&Kind::Else) && !self.can_start_statement() {
            return self.fail("Expected ';' between statements");
        }
        Ok(Stmt::Expression(expr))
    }
    fn parenthesized_condition(&mut self) -> Result<Expr, EngineError> {
        if !self.eat(&Kind::LeftParen) { return self.fail("Expected '(' before condition"); }
        let condition = self.expression(0)?;
        if !self.eat(&Kind::RightParen) { return self.fail("Expected ')' after condition"); }
        Ok(condition)
    }
    fn declaration(&mut self, mutable: bool) -> Result<Stmt, EngineError> {
        let name = match self.advance() {
            Kind::Name(name) => name,
            _ => return self.fail("Expected variable name"),
        };
        if !self.eat(&Kind::Equal) { return self.fail("Expected '=' after variable name"); }
        let initializer = self.expression(0)?;
        self.eat(&Kind::Semicolon);
        if !self.check(&Kind::Eof) && !self.check(&Kind::RightBrace) && !self.check(&Kind::Else) && !self.can_start_statement() {
            return self.fail("Expected ';' after declaration");
        }
        Ok(Stmt::Declaration { name, mutable, initializer })
    }
    fn expression(&mut self, min_bp: u8) -> Result<Expr, EngineError> {
        let token = self.advance();
        let mut lhs = match token {
            Kind::Number(n) => Expr::Literal(Value::Number(n)),
            Kind::String(s) => Expr::Literal(Value::String(s)),
            Kind::True => Expr::Literal(Value::Boolean(true)),
            Kind::False => Expr::Literal(Value::Boolean(false)),
            Kind::Null => Expr::Literal(Value::Null),
            Kind::Name(name) if self.eat(&Kind::Equal) => {
                let value = self.expression(0)?;
                Expr::Assign { name, value: Box::new(value) }
            }
            Kind::Name(name) => Expr::Variable(name),
            operator @ (Kind::Minus | Kind::Plus | Kind::Bang) => {
                let right = self.expression(9)?;
                Expr::Unary { operator, right: Box::new(right) }
            }
            Kind::LeftParen => {
                let expr = self.expression(0)?;
                if !self.eat(&Kind::RightParen) { return self.fail("Expected ')'"); }
                expr
            }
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
            let operator = self.advance();
            let right = self.expression(right_bp)?;
            lhs = Expr::Binary { left: Box::new(lhs), operator, right: Box::new(right) };
        }
        Ok(lhs)
    }
    fn can_start_statement(&self) -> bool {
        matches!(self.peek(), Kind::Let|Kind::Const|Kind::If|Kind::While|Kind::Break|Kind::Continue|Kind::LeftBrace|Kind::Name(_)|Kind::Number(_)|Kind::String(_)|Kind::True|Kind::False|Kind::Null|Kind::LeftParen|Kind::Bang|Kind::Minus|Kind::Plus)
    }
    fn check(&self, kind: &Kind) -> bool { std::mem::discriminant(self.peek()) == std::mem::discriminant(kind) }
    fn peek(&self) -> &Kind { &self.tokens[self.pos].kind }
    fn advance(&mut self) -> Kind {
        let kind = self.tokens[self.pos].kind.clone();
        if kind != Kind::Eof { self.pos += 1; }
        kind
    }
    fn eat(&mut self, kind: &Kind) -> bool { if self.check(kind) { self.advance(); true } else { false } }
    fn fail<T>(&self, message: &str) -> Result<T, EngineError> {
        let token = &self.tokens[self.pos];
        Err(EngineError(format!("{message} at {}:{}", token.line, token.column)))
    }
}

pub struct Interpreter { statements: Vec<Stmt> }
impl Interpreter {
    pub(crate) fn new(tokens: Vec<Token>) -> Result<Self, EngineError> {
        Ok(Self { statements: Parser::new(tokens).parse()? })
    }
    pub fn from_source(source: &str) -> Result<Self, EngineError> { Self::new(Lexer::new(source).scan()?) }
    pub fn execute(self) -> Result<Value, EngineError> { super::evaluator::execute(&self.statements) }
}
