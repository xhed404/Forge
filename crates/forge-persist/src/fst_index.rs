#[derive(Debug, Clone, Default)]
pub struct NameIndex {
    names: Vec<String>,
}

impl NameIndex {
    pub fn insert(&mut self, name: String) {
        self.names.push(name);
    }

    pub fn find(&self, query: &str) -> Vec<&str> {
        self.names
            .iter()
            .filter(|name| name.contains(query))
            .map(String::as_str)
            .collect()
    }
}
