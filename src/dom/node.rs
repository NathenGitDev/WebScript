use std::fmt;

/// An attribute stored on an HTML element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    pub name: String,
    pub value: String,
}

/// A node in WebScript's document tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub kind: NodeKind,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeKind {
    Element { tag_name: String, attributes: Vec<Attribute> },
    Text(String),
    Comment(String),
}

impl Node {
    pub fn element(tag_name: impl Into<String>, attributes: Vec<Attribute>) -> Self {
        Self { kind: NodeKind::Element { tag_name: tag_name.into().to_ascii_lowercase(), attributes }, children: Vec::new() }
    }

    pub fn text(value: impl Into<String>) -> Self {
        Self { kind: NodeKind::Text(value.into()), children: Vec::new() }
    }

    pub fn comment(value: impl Into<String>) -> Self {
        Self { kind: NodeKind::Comment(value.into()), children: Vec::new() }
    }

    pub fn tag_name(&self) -> Option<&str> {
        match &self.kind { NodeKind::Element { tag_name, .. } => Some(tag_name), _ => None }
    }

    pub fn attribute(&self, name: &str) -> Option<&str> {
        match &self.kind {
            NodeKind::Element { attributes, .. } => attributes.iter().find(|a| a.name.eq_ignore_ascii_case(name)).map(|a| a.value.as_str()),
            _ => None,
        }
    }

    pub fn set_attribute(&mut self, name: impl Into<String>, value: impl Into<String>) {
        if let NodeKind::Element { attributes, .. } = &mut self.kind {
            let name = name.into().to_ascii_lowercase();
            if let Some(existing) = attributes.iter_mut().find(|a| a.name == name) {
                existing.value = value.into();
            } else {
                attributes.push(Attribute { name, value: value.into() });
            }
        }
    }

    pub fn append_child(&mut self, child: Node) { self.children.push(child); }

    pub fn text_content(&self) -> String {
        match &self.kind {
            NodeKind::Text(text) => text.clone(),
            NodeKind::Comment(_) => String::new(),
            NodeKind::Element { .. } => self.children.iter().map(Node::text_content).collect(),
        }
    }

    pub fn get_element_by_id(&self, id: &str) -> Option<&Node> {
        if self.attribute("id") == Some(id) { return Some(self); }
        self.children.iter().find_map(|child| child.get_element_by_id(id))
    }

    pub fn get_elements_by_tag_name<'a>(&'a self, name: &str, output: &mut Vec<&'a Node>) {
        if self.tag_name().is_some_and(|tag| name == "*" || tag.eq_ignore_ascii_case(name)) { output.push(self); }
        for child in &self.children { child.get_elements_by_tag_name(name, output); }
    }

    pub fn serialize(&self) -> String {
        match &self.kind {
            NodeKind::Text(text) => escape_text(text),
            NodeKind::Comment(text) => format!("<!--{}-->", text),
            NodeKind::Element { tag_name, attributes } => {
                let mut out = format!("<{}", tag_name);
                for attr in attributes { out.push_str(&format!(" {}=\"{}\"", attr.name, escape_attribute(&attr.value))); }
                out.push('>');
                for child in &self.children { out.push_str(&child.serialize()); }
                if !is_void_element(tag_name) { out.push_str("</"); out.push_str(tag_name); out.push('>'); }
                out
            }
        }
    }
}

pub(crate) fn is_void_element(name: &str) -> bool {
    matches!(name, "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta" | "param" | "source" | "track" | "wbr")
}

fn escape_text(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
fn escape_attribute(value: &str) -> String {
    escape_text(value).replace('"', "&quot;")
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.serialize()) }
}
