use std::collections::HashMap;
use crate::{error::EngineError, Value};

struct Binding { value: Value, mutable: bool }
#[derive(Default)]
pub(super) struct Environment { bindings: HashMap<String, Binding> }
impl Environment {
    pub fn define(&mut self, name: String, value: Value, mutable: bool) -> Result<(), EngineError> {
        if self.bindings.contains_key(&name) {
            return Err(EngineError(format!("SyntaxError: '{name}' has already been declared")));
        }
        self.bindings.insert(name, Binding { value, mutable });
        Ok(())
    }
    pub fn get(&self, name: &str) -> Option<Value> { self.bindings.get(name).map(|binding| binding.value.clone()) }
    pub fn assign(&mut self, name: &str, value: Value) -> Result<(), EngineError> {
        let Some(binding) = self.bindings.get_mut(name) else {
            return Err(EngineError(format!("ReferenceError: {name} is not defined")));
        };
        if !binding.mutable {
            return Err(EngineError(format!("TypeError: Assignment to constant variable '{name}'")));
        }
        binding.value = value;
        Ok(())
    }
}
