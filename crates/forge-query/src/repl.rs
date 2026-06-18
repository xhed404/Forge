use crate::lisp::types::LispValue;
use crate::QueryEngine;

pub fn eval_line(engine: &QueryEngine<'_>, line: &str) -> Result<LispValue, String> {
    engine.eval_source(line)
}
