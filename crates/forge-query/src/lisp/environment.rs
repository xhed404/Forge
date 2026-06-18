use super::types::LispValue;
use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct Environment {
    values: HashMap<String, LispValue>,
}

impl Environment {
    pub fn set(&mut self, name: String, value: LispValue) {
        self.values.insert(name, value);
    }

    pub fn get(&self, name: &str) -> Option<&LispValue> {
        self.values.get(name)
    }
}
