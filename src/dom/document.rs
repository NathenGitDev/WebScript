use super::{Node, NodeKind};

/// A parsed HTML document and its document-element tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub(crate) children: Vec<Node>,
    pub doctype: Option<String>,
}

impl Document {
    pub fn new() -> Self { Self { children: Vec::new(), doctype: None } }

    pub fn document_element(&self) -> Option<&Node> {
        self.children.iter().find(|node| matches!(node.kind, NodeKind::Element { .. }))
    }

    pub fn children(&self) -> &[Node] { &self.children }

    pub fn text_content(&self) -> String {
        self.children.iter().map(Node::text_content).collect()
    }

    pub fn get_element_by_id(&self, id: &str) -> Option<&Node> {
        self.children.iter().find_map(|node| node.get_element_by_id(id))
    }

    pub fn get_elements_by_tag_name(&self, name: &str) -> Vec<&Node> {
        let mut found = Vec::new();
        for child in &self.children { child.get_elements_by_tag_name(name, &mut found); }
        found
    }

    pub fn serialize(&self) -> String {
        let mut output = String::new();
        if let Some(doctype) = &self.doctype { output.push_str("<!DOCTYPE "); output.push_str(doctype); output.push('>'); }
        for child in &self.children { output.push_str(&child.serialize()); }
        output
    }
}

impl Default for Document {
    fn default() -> Self { Self::new() }
}
