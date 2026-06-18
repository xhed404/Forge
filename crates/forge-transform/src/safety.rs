#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafetyOptions {
    pub backup: bool,
    pub verify: bool,
    pub undo: bool,
}
