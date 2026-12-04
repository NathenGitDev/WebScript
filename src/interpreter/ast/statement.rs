use super::Expr;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Stmt {
    Declaration { name: String, mutable: bool, initializer: Expr },
    Expression(Expr),
    Block(Vec<Stmt>),
}
