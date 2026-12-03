//! Tokenization subsystem. Kept separate from parsing and runtime execution.
mod scanner;
mod token;
pub use scanner::Lexer;
pub(crate) use token::{Kind, Token};
