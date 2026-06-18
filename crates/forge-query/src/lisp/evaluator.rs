use super::{ast::Expr, parser::parse, types::LispValue};
use forge_graph::{NodeKind, SemanticGraph};

pub struct QueryEngine<'a> {
    graph: &'a SemanticGraph,
}

impl<'a> QueryEngine<'a> {
    pub fn new(graph: &'a SemanticGraph) -> Self {
        Self { graph }
    }

    pub fn eval_source(&self, source: &str) -> Result<LispValue, String> {
        self.eval(&parse(source)?)
    }

    pub fn eval(&self, expr: &Expr) -> Result<LispValue, String> {
        match expr {
            Expr::List(items) => self.eval_list(items),
            Expr::String(value) => Ok(LispValue::String(value.clone())),
            Expr::Number(value) => Ok(LispValue::Number(*value)),
            Expr::Keyword(value) => Ok(LispValue::String(value.clone())),
            Expr::Symbol(value) if value == "nil" => Ok(LispValue::Nil),
            Expr::Symbol(value) => Ok(LispValue::String(value.clone())),
        }
    }

    fn eval_list(&self, items: &[Expr]) -> Result<LispValue, String> {
        let head = match items.first() {
            Some(Expr::Symbol(symbol)) => symbol.as_str(),
            _ => return Err("list head must be symbol".into()),
        };
        match head {
            "find" => self.eval_find(&items[1..]),
            "count" => match self.eval(items.get(1).ok_or("count expects collection")?)? {
                LispValue::Nodes(nodes) => Ok(LispValue::Number(nodes.len() as f64)),
                _ => Err("count expects nodes".into()),
            },
            _ => Err(format!("unknown function: {head}")),
        }
    }

    fn eval_find(&self, args: &[Expr]) -> Result<LispValue, String> {
        let mut kind = None;
        let mut name = None;
        let mut iter = args.iter();
        while let Some(key) = iter.next() {
            match key {
                Expr::Keyword(key) if key == "kind" => kind = iter.next().and_then(kind_from_expr),
                Expr::Keyword(key) if key == "name" => {
                    name = iter.next().and_then(string_from_expr)
                }
                _ => {}
            }
        }
        Ok(LispValue::Nodes(
            self.graph.find_nodes(kind, name.as_deref()),
        ))
    }
}

fn string_from_expr(expr: &Expr) -> Option<String> {
    match expr {
        Expr::String(value) | Expr::Symbol(value) | Expr::Keyword(value) => Some(value.clone()),
        _ => None,
    }
}

fn kind_from_expr(expr: &Expr) -> Option<NodeKind> {
    match string_from_expr(expr)?.as_str() {
        "function" => Some(NodeKind::Function),
        "struct" => Some(NodeKind::Struct),
        "class" => Some(NodeKind::Class),
        "enum" => Some(NodeKind::Enum),
        "file" => Some(NodeKind::File),
        "module" => Some(NodeKind::Module),
        _ => None,
    }
}
