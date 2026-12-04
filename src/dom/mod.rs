//! Document Object Model primitives used by the HTML parser and future host APIs.
mod document;
mod node;

pub use document::Document;
pub use node::{Attribute, Node, NodeKind};
