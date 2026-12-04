use crate::dom::{Document, Node};
use super::tokenizer::{HtmlToken, HtmlTokenizer};
use crate::error::EngineError;

/// Build a DOM tree from HTML source using the current stack-based tree builder.
/// The tokenizer is standards-oriented; the full WHATWG insertion-mode algorithm
/// is being implemented incrementally.
pub struct HtmlParser;

impl HtmlParser {
    pub fn parse(source: &str) -> Result<Document, EngineError> {
        let (tokens, doctype) = HtmlTokenizer::new(source).tokenize()?;
        let mut document = Document::new();
        document.doctype = doctype;
        let mut stack: Vec<Node> = Vec::new();

        for token in tokens {
            match token {
                HtmlToken::Text(text) => {
                    if !text.is_empty() { current_children(&mut stack, &mut document).push(Node::text(text)); }
                }
                HtmlToken::Comment(text) => current_children(&mut stack, &mut document).push(Node::comment(text)),
                HtmlToken::StartTag { name, attributes, self_closing: _ } => {
                    apply_implied_end_tags(&mut stack, &name, &mut document);
                    let node = Node::element(name.clone(), attributes);
                    // In the HTML namespace, a trailing solidus does not close
                    // non-void elements. Foreign-content handling is added later.
                    if is_void_element(&name) {
                        current_children(&mut stack, &mut document).push(node);
                    } else { stack.push(node); }
                }
                HtmlToken::EndTag(name) => {
                    if let Some(index) = stack.iter().rposition(|node| node.tag_name() == Some(name.as_str())) {
                        while stack.len() > index {
                            let completed = stack.pop().expect("stack index checked");
                            current_children(&mut stack, &mut document).push(completed);
                        }
                    }
                }
            }
        }
        while let Some(node) = stack.pop() { current_children(&mut stack, &mut document).push(node); }
        Ok(document)
    }
}

fn current_children<'a>(stack: &'a mut [Node], document: &'a mut Document) -> &'a mut Vec<Node> {
    if let Some(parent) = stack.last_mut() { &mut parent.children } else { &mut document.children }
}

fn apply_implied_end_tags(stack: &mut Vec<Node>, incoming: &str, document: &mut Document) {
    let should_close = match incoming {
        "li" => Some("li"),
        "dt" | "dd" => stack.last().and_then(Node::tag_name).filter(|n| *n == "dt" || *n == "dd"),
        "option" => Some("option"),
        "p" | "address" | "article" | "aside" | "blockquote" | "div" | "dl" | "fieldset" | "footer" | "form" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "header" | "hr" | "main" | "nav" | "ol" | "pre" | "section" | "table" | "ul" => Some("p"),
        _ => None,
    };
    if let Some(tag) = should_close {
        if let Some(index) = stack.iter().rposition(|node| node.tag_name() == Some(tag)) {
            while stack.len() > index {
                let completed = stack.pop().expect("stack index checked");
                current_children(stack, document).push(completed);
            }
        }
    }
}

fn is_void_element(name: &str) -> bool {
    matches!(name, "area" | "base" | "basefont" | "bgsound" | "br" | "col" | "embed" | "hr" |
        "img" | "input" | "keygen" | "link" | "meta" | "param" | "source" | "track" | "wbr")
}
