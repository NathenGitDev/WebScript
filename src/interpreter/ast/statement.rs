use super::Expr;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Stmt {
    Declaration { name: String, mutable: bool, initializer: Expr },
    Expression(Expr),
    Block(Vec<Stmt>),
    If { condition: Expr, then_branch: Box<Stmt>, else_branch: Option<Box<Stmt>> },
    While { condition: Expr, body: Box<Stmt> },
    Break,
    Continue,
}
