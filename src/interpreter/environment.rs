use std::{cell::RefCell, collections::HashMap, rc::Rc};
use crate::{error::EngineError, Value};

struct Binding { value: Value, mutable: bool }
pub(super) type EnvironmentRef = Rc<RefCell<Environment>>;

#[derive(Default)]
pub(super) struct Environment {
    bindings: HashMap<String, Binding>,
    enclosing: Option<EnvironmentRef>,
}

impl Environment {
    pub fn new() -> EnvironmentRef { Rc::new(RefCell::new(Self::default())) }
    pub fn child(parent: EnvironmentRef) -> EnvironmentRef {
        Rc::new(RefCell::new(Self { bindings: HashMap::new(), enclosing: Some(parent) }))
    }
    pub fn define(env: &EnvironmentRef, name: String, value: Value, mutable: bool) -> Result<(), EngineError> {
        let mut current = env.borrow_mut();
        if current.bindings.contains_key(&name) {
            return Err(EngineError(format!("SyntaxError: '{name}' has already been declared")));
        }
        current.bindings.insert(name, Binding { value, mutable });
        Ok(())
    }
    pub fn get(env: &EnvironmentRef, name: &str) -> Option<Value> {
        let (value, parent) = {
            let current = env.borrow();
            (current.bindings.get(name).map(|binding| binding.value.clone()), current.enclosing.clone())
        };
        value.or_else(|| parent.and_then(|outer| Self::get(&outer, name)))
    }
    pub fn assign(env: &EnvironmentRef, name: &str, value: Value) -> Result<(), EngineError> {
        let parent = {
            let mut current = env.borrow_mut();
            if let Some(binding) = current.bindings.get_mut(name) {
                if !binding.mutable {
                    return Err(EngineError(format!("TypeError: Assignment to constant variable '{name}'")));
                }
                binding.value = value;
                return Ok(());
            }
            current.enclosing.clone()
        };
        match parent {
            Some(outer) => Self::assign(&outer, name, value),
            None => Err(EngineError(format!("ReferenceError: {name} is not defined"))),
        }
    }
}
