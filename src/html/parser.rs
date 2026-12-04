use crate::dom::{Document, Node};
use super::tokenizer::{HtmlToken, HtmlTokenizer};
use crate::error::EngineError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InsertionMode {
    BeforeHtml,
    BeforeHead,
    InHead,
    AfterHead,
    InBody,
}

/// Stack-based HTML tree builder. The insertion-mode dispatcher currently
/// implements the document skeleton and core head/body rules; table, template,
/// foreign-content, and adoption-agency modes are being added incrementally.
pub struct HtmlParser;

impl HtmlParser {
    pub fn parse(source: &str) -> Result<Document, EngineError> {
        let (tokens, doctype) = HtmlTokenizer::new(source).tokenize()?;
        let mut document = Document::new();
        document.doctype = doctype;
        let mut stack: Vec<Node> = Vec::new();
        let mut mode = InsertionMode::BeforeHtml;

        let mut cursor = 0;
        while cursor < tokens.len() {
            let token = tokens[cursor].clone();
            let mut reprocess = true;
            while reprocess {
                reprocess = false;
                match mode {
                    InsertionMode::BeforeHtml => match token {
                        HtmlToken::Text(ref text) if text.chars().all(is_html_space) => {}
                        HtmlToken::Comment(ref text) => document.children.push(Node::comment(text.clone())),
                        HtmlToken::StartTag { ref name, ref attributes, .. } if name == "html" => {
                            stack.push(Node::element(name.clone(), attributes.clone()));
                            mode = InsertionMode::BeforeHead;
                        }
                        _ => {
                            stack.push(Node::element("html", Vec::new()));
                            mode = InsertionMode::BeforeHead;
                            reprocess = true;
                        }
                    },
                    InsertionMode::BeforeHead => match token {
                        HtmlToken::Text(ref text) if text.chars().all(is_html_space) => {}
                        HtmlToken::Comment(ref text) => current_children(&mut stack, &mut document).push(Node::comment(text.clone())),
                        HtmlToken::StartTag { ref name, ref attributes, .. } if name == "html" => {}
                        HtmlToken::StartTag { ref name, ref attributes, .. } if name == "head" => {
                            stack.push(Node::element(name.clone(), attributes.clone()));
                            mode = InsertionMode::InHead;
                        }
                        HtmlToken::EndTag(ref name) if matches!(name.as_str(), "head" | "body" | "html" | "br") => {}
                        _ => {
                            stack.push(Node::element("head", Vec::new()));
                            mode = InsertionMode::InHead;
                            reprocess = true;
                        }
                    },
                    InsertionMode::InHead => match token {
                        HtmlToken::Text(ref text) if text.chars().all(is_html_space) => {
                            current_children(&mut stack, &mut document).push(Node::text(text.clone()));
                        }
                        HtmlToken::Text(ref text) if matches!(stack.last().and_then(Node::tag_name), Some("title" | "style" | "script" | "noscript" | "noframes")) => {
                            current_children(&mut stack, &mut document).push(Node::text(text.clone()));
                        }
                        HtmlToken::Text(_) => {
                            close_through(&mut stack, "head", &mut document);
                            mode = InsertionMode::AfterHead;
                            reprocess = true;
                        }
                        HtmlToken::Comment(ref text) => current_children(&mut stack, &mut document).push(Node::comment(text.clone())),
                        HtmlToken::StartTag { ref name, ref attributes, .. } if name == "html" => {}
                        HtmlToken::StartTag { ref name, ref attributes, .. } if name == "head" => {}
                        HtmlToken::StartTag { ref name, ref attributes, .. } if is_void_head_element(name) => {
                            current_children(&mut stack, &mut document).push(Node::element(name.clone(), attributes.clone()));
                        }
                        HtmlToken::StartTag { ref name, ref attributes, .. } if matches!(name.as_str(), "title" | "style" | "script" | "noscript" | "noframes" | "noframes") => {
                            stack.push(Node::element(name.clone(), attributes.clone()));
                        }
                        HtmlToken::EndTag(ref name) if matches!(name.as_str(), "title" | "style" | "script" | "noscript" | "noframes") => {
                            close_through(&mut stack, name, &mut document);
                        }
                        HtmlToken::EndTag(ref name) if name == "head" => {
                            close_through(&mut stack, "head", &mut document);
                            mode = InsertionMode::AfterHead;
                        }
                        HtmlToken::EndTag(ref name) if matches!(name.as_str(), "body" | "html" | "br") => {
                            close_through(&mut stack, "head", &mut document);
                            mode = InsertionMode::AfterHead;
                            reprocess = true;
                        }
                        HtmlToken::EndTag(_) => {}
                        _ => {
                            close_through(&mut stack, "head", &mut document);
                            mode = InsertionMode::AfterHead;
                            reprocess = true;
                        }
                    },
                    InsertionMode::AfterHead => match token {
                        HtmlToken::Text(ref text) if text.chars().all(is_html_space) => {
                            current_children(&mut stack, &mut document).push(Node::text(text.clone()));
                        }
                        HtmlToken::Comment(ref text) => current_children(&mut stack, &mut document).push(Node::comment(text.clone())),
                        HtmlToken::StartTag { ref name, ref attributes, .. } if name == "html" => {}
                        HtmlToken::StartTag { ref name, ref attributes, .. } if name == "body" => {
                            stack.push(Node::element(name.clone(), attributes.clone()));
                            mode = InsertionMode::InBody;
                        }
                        HtmlToken::EndTag(ref name) if matches!(name.as_str(), "body" | "html" | "br") => {}
                        _ => {
                            stack.push(Node::element("body", Vec::new()));
                            mode = InsertionMode::InBody;
                            reprocess = true;
                        }
                    },
                    InsertionMode::InBody => {
                        match token {
                            HtmlToken::Text(ref text) => {
                                if !text.is_empty() { current_children(&mut stack, &mut document).push(Node::text(text.clone())); }
                            }
                            HtmlToken::Comment(ref text) => current_children(&mut stack, &mut document).push(Node::comment(text.clone())),
                            HtmlToken::StartTag { ref name, ref attributes, .. } if name == "html" || name == "body" => {}
                            HtmlToken::StartTag { ref name, ref attributes, .. } => {
                                close_implied_for_start_tag(&mut stack, name, &mut document);
                                let node = Node::element(name.clone(), attributes.clone());
                                if is_void_element(name) {
                                    current_children(&mut stack, &mut document).push(node);
                                } else {
                                    stack.push(node);
                                }
                            }
                            HtmlToken::EndTag(ref name) if name == "body" => {}
                            HtmlToken::EndTag(ref name) if name == "html" => {}
                            HtmlToken::EndTag(ref name) => {
                                if stack.iter().any(|node| node.tag_name() == Some(name.as_str())) {
                                    close_through(&mut stack, name, &mut document);
                                }
                            }
                        }
                    }
                }
            }
            cursor += 1;
        }

        while let Some(node) = stack.pop() {
            current_children(&mut stack, &mut document).push(node);
        }
        Ok(document)
    }
}

fn is_html_space(ch: char) -> bool { matches!(ch, '\t' | '\n' | '\x0c' | ' ') }

fn current_children<'a>(stack: &'a mut [Node], document: &'a mut Document) -> &'a mut Vec<Node> {
    if let Some(parent) = stack.last_mut() { &mut parent.children } else { &mut document.children }
}

fn close_through(stack: &mut Vec<Node>, name: &str, document: &mut Document) {
    if let Some(index) = stack.iter().rposition(|node| node.tag_name() == Some(name)) {
        while stack.len() > index {
            let completed = stack.pop().expect("stack index checked");
            current_children(stack, document).push(completed);
        }
    }
}

fn close_implied_for_start_tag(stack: &mut Vec<Node>, incoming: &str, document: &mut Document) {
    let target = match incoming {
        "li" => Some("li"),
        "dt" | "dd" => stack.iter().rev().find_map(|node| match node.tag_name() {
            Some("dt") => Some("dt"), Some("dd") => Some("dd"), _ => None,
        }),
        "option" => Some("option"),
        "p" | "address" | "article" | "aside" | "blockquote" | "div" | "dl" | "fieldset" | "footer" |
        "form" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "header" | "hr" | "main" | "nav" |
        "ol" | "pre" | "section" | "table" | "ul" => Some("p"),
        _ => None,
    };
    if let Some(name) = target {
        if stack.iter().any(|node| node.tag_name() == Some(name)) { close_through(stack, name, document); }
    }
}

fn is_void_head_element(name: &str) -> bool {
    matches!(name, "base" | "basefont" | "bgsound" | "link" | "meta")
}

fn is_void_element(name: &str) -> bool {
    matches!(name, "area" | "base" | "basefont" | "bgsound" | "br" | "col" | "embed" | "hr" |
        "img" | "input" | "keygen" | "link" | "meta" | "param" | "source" | "track" | "wbr")
}
