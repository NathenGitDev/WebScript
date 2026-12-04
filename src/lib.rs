//! WebScript: an independently implemented JavaScript engine and browser-engine foundation in Rust.
pub mod dom;
pub mod error;
pub mod gc;
pub mod html;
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

/// Tokenize, parse into an AST, and execute a JavaScript source program.
pub fn run(source: &str) -> Result<Value, EngineError> { Interpreter::from_source(source)?.execute() }

/// Parse HTML into WebScript's native DOM representation.
pub fn parse_html(source: &str) -> Result<dom::Document, EngineError> { html::parse(source) }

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
    #[test] fn block_scope_does_not_leak() { assert_eq!(run("let value = 1; { let value = 9; value; } value").unwrap(), Value::Number(1.0)); }
    #[test] fn nested_scope_can_assign_outer_binding() { assert_eq!(run("let value = 1; { value = 8; } value").unwrap(), Value::Number(8.0)); }
    #[test] fn nested_scope_cannot_assign_outer_const() { assert!(run("const value = 1; { value = 8; }").unwrap_err().to_string().contains("constant")); }
    #[test] fn block_local_name_is_not_visible_outside() { assert!(run("{ let hidden = 3; } hidden").unwrap_err().to_string().contains("not defined")); }
    #[test] fn if_runs_true_branch() { assert_eq!(run("let x = 0; if (true) { x = 4; } x").unwrap(), Value::Number(4.0)); }
    #[test] fn else_runs_when_condition_is_false() { assert_eq!(run("let x = 1; if (false) x = 2; else x = 7; x").unwrap(), Value::Number(7.0)); }
    #[test] fn while_repeats_until_condition_is_false() { assert_eq!(run("let x = 0; while (x < 5) { x = x + 1; } x").unwrap(), Value::Number(5.0)); }
    #[test] fn break_exits_loop() { assert_eq!(run("let x = 0; while (true) { x = x + 1; if (x == 3) break; } x").unwrap(), Value::Number(3.0)); }
    #[test] fn continue_skips_to_next_iteration() { assert_eq!(run("let x = 0; let sum = 0; while (x < 5) { x = x + 1; if (x == 3) continue; sum = sum + x; } sum").unwrap(), Value::Number(12.0)); }
    #[test] fn break_outside_loop_is_rejected() { assert!(run("break;").unwrap_err().to_string().contains("outside a loop")); }
    #[test] fn continue_outside_loop_is_rejected() { assert!(run("continue;").unwrap_err().to_string().contains("outside a loop")); }

    #[test]
    fn html_parser_builds_document_and_elements() {
        let document = parse_html("<!doctype html><html><body><h1 id='title'>Hello &amp; world</h1></body></html>").unwrap();
        assert_eq!(document.doctype.as_deref(), Some("html"));
        assert_eq!(document.get_element_by_id("title").unwrap().text_content(), "Hello & world");
        assert_eq!(document.get_elements_by_tag_name("h1").len(), 1);
    }

    #[test]
    fn html_parser_handles_attributes_void_elements_and_comments() {
        let document = parse_html("<div class=card data-x='1'><!-- note --><img src='x.png'><p>Text</p></div>").unwrap();
        let div = document.get_elements_by_tag_name("div")[0];
        assert_eq!(div.attribute("class"), Some("card"));
        assert_eq!(div.attribute("data-x"), Some("1"));
        assert!(div.serialize().contains("<!-- note -->"));
        assert!(div.serialize().contains("<img src=\"x.png\">"));
    }

    #[test]
    fn html_parser_closes_common_implicitly_closed_elements() {
        let document = parse_html("<ul><li>one<li>two</ul>").unwrap();
        assert_eq!(document.get_elements_by_tag_name("li").len(), 2);
        assert_eq!(document.text_content(), "onetwo");
    }

    #[test]
    fn html_dom_serialization_escapes_text() {
        let document = parse_html("<p>1 &lt; 2</p>").unwrap();
        assert!(document.serialize().contains("1 &lt; 2"));
    }
}
