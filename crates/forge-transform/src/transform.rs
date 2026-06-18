#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransformKind {
    StructuralReplace,
    Rename,
    Move,
    Inline,
    Extract,
    Add,
    Remove,
    ApiMigration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformPlan {
    pub name: String,
    pub kind: TransformKind,
    pub dry_run: bool,
}
