use std::collections::HashMap;
use crate::Value;

#[derive(Default)]
pub(super) struct Environment { bindings: HashMap<String, Value> }
impl Environment {
    pub fn define(&mut self, name: String, value: Value) { self.bindings.insert(name, value); }
    pub fn get(&self, name: &str) -> Option<Value> { self.bindings.get(name).cloned() }
}
