use crate::Severity;
use forge_core::{Location, SymbolId};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct AutoFix {
    pub description: String,
    pub replacement: String,
}

#[derive(Debug, Clone)]
pub struct Violation {
    pub message: String,
    pub location: Option<Location>,
    pub symbol: Option<SymbolId>,
    pub suggestion: Option<String>,
    pub fix: Option<AutoFix>,
}

#[derive(Debug, Clone)]
pub struct RuleResult {
    pub rule_name: String,
    pub passed: bool,
    pub severity: Severity,
    pub violations: Vec<Violation>,
    pub execution_time: Duration,
}
