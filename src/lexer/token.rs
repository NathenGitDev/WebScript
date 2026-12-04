#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Kind {
    Number(f64), String(String), Name(String),
    Let, Const, True, False, Null, If, Else, While, Break, Continue,
    Plus, Minus, Star, Slash, Percent, Equal, EqualEqual, Bang, BangEqual,
    Less, LessEqual, Greater, GreaterEqual,
    LeftParen, RightParen, LeftBrace, RightBrace, Semicolon, Eof,
}
#[derive(Debug, Clone)]
pub(crate) struct Token { pub kind: Kind, pub line: usize, pub column: usize }
