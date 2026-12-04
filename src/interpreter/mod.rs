//! Parsing, syntax-tree construction, and execution subsystem.
mod ast;
mod environment;
mod evaluator;
mod parser;
pub use parser::Interpreter;
