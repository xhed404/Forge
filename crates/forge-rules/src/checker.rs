use crate::{Rule, RuleResult};
use std::time::Instant;

pub struct RuleEngine {
    rules: Vec<Rule>,
}

impl RuleEngine {
    pub fn new(rules: Vec<Rule>) -> Self {
        Self { rules }
    }

    pub fn check(&self) -> Vec<RuleResult> {
        self.rules
            .iter()
            .map(|rule| {
                let started = Instant::now();
                RuleResult {
                    rule_name: rule.name.clone(),
                    passed: true,
                    severity: rule.severity,
                    violations: Vec::new(),
                    execution_time: started.elapsed(),
                }
            })
            .collect()
    }
}
