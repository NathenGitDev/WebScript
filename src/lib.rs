//! WebScript: an independently implemented JavaScript engine foundation in Rust.
pub mod error;
pub mod gc;
pub mod interpreter;
pub mod lexer;

use std::fmt;
pub use error::EngineError;
pub use interpreter::Interpreter;

#[derive(Debug,Clone,PartialEq)]
pub enum Value { Number(f64), String(String), Boolean(bool), Null }
impl fmt::Display for Value {
    fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{
        match self {
            Value::Number(n) if n.fract()==0.0=>write!(f,"{}",*n as i64),
            Value::Number(n)=>write!(f,"{n}"),Value::String(s)=>f.write_str(s),
            Value::Boolean(b)=>write!(f,"{b}"),Value::Null=>f.write_str("null"),
        }
    }
}
/// Tokenize, parse, and execute a source program.
pub fn run(source:&str)->Result<Value,EngineError>{Interpreter::from_source(source)?.execute()}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn arithmetic_precedence(){assert_eq!(run("2 + 3 * 4").unwrap(),Value::Number(14.0));}
    #[test] fn variables(){assert_eq!(run("let base = 6; base * 7").unwrap(),Value::Number(42.0));}
    #[test] fn strings(){assert_eq!(run("'web' + 'script'").unwrap(),Value::String("webscript".into()));}
    #[test] fn comparisons(){assert_eq!(run("4 >= 3").unwrap(),Value::Boolean(true));}
}
