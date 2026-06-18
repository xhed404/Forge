use crate::TransformPlan;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Migration {
    pub name: String,
    pub transforms: Vec<TransformPlan>,
}
