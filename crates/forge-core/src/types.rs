use std::{collections::BTreeMap, ops::Range};

pub type FileId = u64;
pub type SymbolId = u64;
pub type NodeId = u64;
pub type EdgeId = u64;
pub type ScopeId = u64;
pub type ReferenceId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub enum Language {
    Rust,
    C,
    Cpp,
    Java,
    Python,
    TypeScript,
    JavaScript,
    Go,
    Clojure,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub enum SymbolKind {
    Function,
    Method,
    Class,
    Struct,
    Enum,
    Union,
    Trait,
    Interface,
    Variable,
    Constant,
    Static,
    Field,
    Property,
    Module,
    Namespace,
    Package,
    TypeAlias,
    Macro,
    Attribute,
    Import,
    ImplBlock,
    GenericParameter,
    Closure,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Visibility {
    Public,
    Private,
    Protected,
    Crate,
    Package,
    Module(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    pub file: FileId,
    pub start_line: u32,
    pub start_col: u32,
    pub end_line: u32,
    pub end_col: u32,
    pub byte_range: Range<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeRef {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenericParam {
    pub name: String,
    pub bounds: Vec<TypeRef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub type_ref: Option<TypeRef>,
    pub default_value: Option<String>,
    pub is_mutable: bool,
    pub is_variadic: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    pub parameters: Vec<Parameter>,
    pub return_type: Option<TypeRef>,
    pub generic_params: Vec<GenericParam>,
    pub is_async: bool,
    pub is_unsafe: bool,
    pub is_const: bool,
    pub is_static: bool,
    pub throws: Vec<TypeRef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeInfo {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    pub name: String,
    pub value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Symbol {
    pub id: SymbolId,
    pub name: String,
    pub qualified_name: String,
    pub kind: SymbolKind,
    pub visibility: Visibility,
    pub location: Location,
    pub scope: ScopeId,
    pub signature: Option<Signature>,
    pub type_info: Option<TypeInfo>,
    pub attributes: Vec<Attribute>,
    pub documentation: Option<String>,
    pub references: Vec<ReferenceId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    pub location: Option<Location>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Import {
    pub path: String,
    pub alias: Option<String>,
    pub location: Location,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub id: ReferenceId,
    pub name: String,
    pub location: Location,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Value>),
    Object(BTreeMap<String, Value>),
}
