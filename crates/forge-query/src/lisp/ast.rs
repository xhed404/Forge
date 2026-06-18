#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    List(Vec<Expr>),
    Symbol(String),
    String(String),
    Keyword(String),
    Number(f64),
}
