use super::{ast::Expr, lexer::tokenize};

pub fn parse(input: &str) -> Result<Expr, String> {
    let tokens = tokenize(input);
    let (expr, index) = parse_at(&tokens, 0)?;
    if index == tokens.len() {
        Ok(expr)
    } else {
        Err("unexpected trailing tokens".into())
    }
}

fn parse_at(tokens: &[String], mut index: usize) -> Result<(Expr, usize), String> {
    let token = tokens
        .get(index)
        .ok_or_else(|| "unexpected end".to_string())?;
    if token == "(" {
        index += 1;
        let mut items = Vec::new();
        while tokens.get(index).map(|token| token.as_str()) != Some(")") {
            let (expr, next) = parse_at(tokens, index)?;
            items.push(expr);
            index = next;
            if index >= tokens.len() {
                return Err("unclosed list".into());
            }
        }
        Ok((Expr::List(items), index + 1))
    } else if token == ")" {
        Err("unexpected close".into())
    } else if token.starts_with('"') && token.ends_with('"') {
        Ok((Expr::String(token.trim_matches('"').to_string()), index + 1))
    } else if let Some(keyword) = token.strip_prefix(':') {
        Ok((Expr::Keyword(keyword.to_string()), index + 1))
    } else if let Ok(number) = token.parse::<f64>() {
        Ok((Expr::Number(number), index + 1))
    } else {
        Ok((Expr::Symbol(token.to_string()), index + 1))
    }
}
