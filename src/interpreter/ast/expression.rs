use crate::Value;
use crate::lexer::Kind;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Expr {
    Literal(Value),
    Variable(String),
    Assign { name: String, value: Box<Expr> },
    Unary { operator: Kind, right: Box<Expr> },
    Binary { left: Box<Expr>, operator: Kind, right: Box<Expr> },
}
