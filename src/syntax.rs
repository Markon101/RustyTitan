//! One line per binding. Locations live outside structural equality.
use crate::{Diagnostic, Span};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(untagged)]
/// One typed observation. JSON uses plain integers and booleans.
pub enum Value {
    /// Signed integer.
    Int(i64),
    /// Truth value.
    Bool(bool),
}

impl Value {
    pub(crate) fn kind(self) -> &'static str {
        match self {
            Self::Int(_) => "i64",
            Self::Bool(_) => "bool",
        }
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub(crate) enum Atom {
    Literal(Value),
    Name(String),
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Op {
    Add,
    Sub,
    Mul,
    Rem,
    Eq,
    Lt,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Expr {
    pub(crate) left: Atom,
    pub(crate) binary: Option<(Op, Atom)>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Binding {
    pub(crate) span: Span,
    pub(crate) expr: Expr,
    pub(crate) deps: BTreeSet<String>,
}

pub(crate) type Graph = BTreeMap<String, Binding>;

fn identifier(s: &str) -> bool {
    s.len() <= 64
        && s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn atom(s: &str, span: Span) -> Result<Atom, Diagnostic> {
    match s {
        "true" | "false" => Ok(Atom::Literal(Value::Bool(s == "true"))),
        _ if identifier(s) => Ok(Atom::Name(s.into())),
        _ if s
            .strip_prefix('-')
            .unwrap_or(s)
            .starts_with(|c: char| c.is_ascii_digit()) =>
        {
            s.parse()
                .map(|i| Atom::Literal(Value::Int(i)))
                .map_err(|_| span.error("integer", "expected a signed 64-bit decimal integer"))
        }
        _ => Err(span.error("atom", "expected an integer, boolean or name")),
    }
}

fn parse_line(line: &str, span: Span) -> Result<(String, Binding), Diagnostic> {
    let mut words = line.split_ascii_whitespace();
    let (Some(name), Some("="), Some(first)) = (words.next(), words.next(), words.next()) else {
        return Err(span.error("syntax", "try 'main = step % 4' with spaces between tokens"));
    };
    if !identifier(name) || matches!(name, "true" | "false" | "step") {
        return Err(span.error(
            "name",
            "expected a non-reserved ASCII identifier (1..64 bytes)",
        ));
    }
    let left = atom(first, span)?;
    let binary = match (words.next(), words.next(), words.next()) {
        (None, None, None) => None,
        (Some(token), Some(right), None) => {
            let op = match token {
                "+" => Op::Add,
                "-" => Op::Sub,
                "*" => Op::Mul,
                "%" => Op::Rem,
                "==" => Op::Eq,
                "<" => Op::Lt,
                _ => return Err(span.error("operator", "expected + - * % == or <")),
            };
            Some((op, atom(right, span)?))
        }
        _ => {
            return Err(span.error(
                "syntax",
                "use one operation per line and name intermediate results",
            ));
        }
    };
    let expr = Expr { left, binary };
    let deps = std::iter::once(&expr.left)
        .chain(expr.binary.as_ref().map(|(_, right)| right))
        .filter_map(|a| match a {
            Atom::Name(n) if n != "step" => Some(n.clone()),
            _ => None,
        })
        .collect();
    Ok((name.into(), Binding { span, expr, deps }))
}

pub(crate) fn parse(source: &str) -> Result<Graph, Diagnostic> {
    if source.len() > crate::MAX_BYTES {
        return Err(Diagnostic::new("size", "source exceeds 65536 bytes"));
    }
    let mut graph = Graph::new();
    let mut offset = 0;
    for raw in source.split_inclusive('\n') {
        let code = raw.split_once('#').map_or(raw, |(code, _)| code);
        let start = offset + code.len() - code.trim_ascii_start().len();
        offset += raw.len();
        let line = code.trim_ascii();
        if line.is_empty() {
            continue;
        }
        let span = Span {
            start,
            end: start + line.len(),
        };
        let (name, binding) = parse_line(line, span)?;
        if graph.contains_key(&name) {
            return Err(span.error("duplicate", format!("duplicate definition of {name}")));
        }
        if graph.len() >= 512 {
            return Err(span.error("size", "at most 512 definitions"));
        }
        graph.insert(name, binding);
    }
    if !graph.contains_key("main") {
        return Err(Diagnostic::new("entry", "the band needs a main definition"));
    }
    Ok(graph)
}
