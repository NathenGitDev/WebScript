use std::collections::HashMap;
use super::GcRef;

/// Heap-managed values. References are explicit so the collector can trace object graphs.
#[derive(Debug, Clone, PartialEq)]
pub enum HeapObject {
    String(String),
    Array(Vec<GcRef>),
    Object(HashMap<String, GcRef>),
}
impl HeapObject {
    pub(crate) fn references(&self)->Vec<GcRef>{
        match self {
            HeapObject::String(_)=>Vec::new(),
            HeapObject::Array(items)=>items.clone(),
            HeapObject::Object(properties)=>properties.values().copied().collect(),
        }
    }
}
