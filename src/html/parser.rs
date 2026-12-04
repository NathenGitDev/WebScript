use crate::dom::{Document, Node};
use super::tokenizer::{HtmlToken, HtmlTokenizer};
use crate::error::EngineError;

/// Build a DOM tree from HTML source using a stack-based tree builder.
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
                HtmlToken::StartTag { name, attributes, self_closing } => {
                    apply_implied_end_tags(&mut stack, &name, &mut document);
                    let node = Node::element(name.clone(), attributes);
                    if self_closing || is_void_element(&name) {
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
                HtmlToken::Doctype(_) => {}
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
    matches!(name, "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta" | "param" | "source" | "track" | "wbr")
}
