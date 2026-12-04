//! WebScript: an independently implemented JavaScript engine foundation in Rust.
pub mod error;
pub mod gc;
pub mod interpreter;
pub mod lexer;

use std::fmt;
pub use error::EngineError;
pub use interpreter::Interpreter;

#[derive(Debug, Clone, PartialEq)]
pub enum Value { Number(f64), String(String), Boolean(bool), Null }
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Number(n) if n.fract() == 0.0 => write!(f, "{}", *n as i64),
            Value::Number(n) => write!(f, "{n}"),
            Value::String(s) => f.write_str(s),
            Value::Boolean(b) => write!(f, "{b}"),
            Value::Null => f.write_str("null"),
        }
    }
}
/// Tokenize, parse into an AST, and execute a source program.
pub fn run(source: &str) -> Result<Value, EngineError> { Interpreter::from_source(source)?.execute() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn arithmetic_precedence() { assert_eq!(run("2 + 3 * 4").unwrap(), Value::Number(14.0)); }
    #[test] fn variables() { assert_eq!(run("let base = 6; base * 7").unwrap(), Value::Number(42.0)); }
    #[test] fn strings() { assert_eq!(run("'web' + 'script'").unwrap(), Value::String("webscript".into())); }
    #[test] fn comparisons() { assert_eq!(run("4 >= 3").unwrap(), Value::Boolean(true)); }
    #[test] fn line_and_block_comments() { assert_eq!(run("// header\nlet n = 4; /* middle */ n * 2").unwrap(), Value::Number(8.0)); }
    #[test] fn exponent_numbers() { assert_eq!(run("2e3 + 5").unwrap(), Value::Number(2005.0)); }
    #[test] fn mutable_assignment() { assert_eq!(run("let count = 1; count = count + 1; count").unwrap(), Value::Number(2.0)); }
    #[test] fn const_assignment_is_rejected() { assert!(run("const count = 1; count = 2").unwrap_err().to_string().contains("constant")); }
    #[test] fn duplicate_declaration_is_rejected() { assert!(run("let x = 1; let x = 2").is_err()); }
    #[test] fn unicode_identifiers() { assert_eq!(run("let café = 3; café + 1").unwrap(), Value::Number(4.0)); }
    #[test] fn block_scope_does_not_leak() {
        assert_eq!(run("let value = 1; { let value = 9; value; } value").unwrap(), Value::Number(1.0));
    }
    #[test] fn nested_scope_can_assign_outer_binding() {
        assert_eq!(run("let value = 1; { value = 8; } value").unwrap(), Value::Number(8.0));
    }
    #[test] fn nested_scope_cannot_assign_outer_const() {
        assert!(run("const value = 1; { value = 8; }").unwrap_err().to_string().contains("constant"));
    }
    #[test] fn block_local_name_is_not_visible_outside() {
        assert!(run("{ let hidden = 3; } hidden").unwrap_err().to_string().contains("not defined"));
    }
}
