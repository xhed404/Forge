use crate::{OutputFormat, Result};
use forge_rules::{builtin_rules, RuleEngine};

pub fn run(rule: Option<String>, strict: bool, fix: bool, _format: OutputFormat) -> Result<()> {
    let rules = builtin_rules::default_rules()
        .into_iter()
        .filter(|item| rule.as_ref().map(|name| &item.name == name).unwrap_or(true))
        .collect();
    let results = RuleEngine::new(rules).check();
    println!(
        "{{\"strict\":{},\"fix\":{},\"results\":{}}}",
        strict,
        fix,
        results.len()
    );
    Ok(())
}
