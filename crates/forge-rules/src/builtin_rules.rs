use crate::{Rule, Severity};

pub fn default_rules() -> Vec<Rule> {
    vec![Rule {
        name: "no-circular-deps".into(),
        severity: Severity::Error,
        description: "No circular dependencies between modules".into(),
        check: "(empty? (find-cycles :kind :module))".into(),
    }]
}
