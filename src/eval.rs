//! Schedule every binding, including those outside the main dependency cone.
use crate::syntax::{Atom, Binding, Graph, Op, Value};
use crate::{Diagnostic, STEPS};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) type Table = [Value; STEPS];
pub(crate) type Tables = BTreeMap<String, Table>;

/// Kahn's algorithm keeps long chains off the call stack. Breaking ties by
/// name also fixes which diagnostic wins when multiple errors are possible.
pub(crate) fn schedule(graph: &Graph) -> Result<Vec<&str>, Diagnostic> {
    let mut users = BTreeMap::<&str, Vec<&str>>::new();
    let mut pending = BTreeMap::new();
    let mut ready = BTreeSet::new();
    for (name, binding) in graph {
        pending.insert(name.as_str(), binding.deps.len());
        if binding.deps.is_empty() {
            ready.insert(name.as_str());
        }
        for dep in &binding.deps {
            if !graph.contains_key(dep) {
                return Err(binding
                    .span
                    .error("unknown", format!("{name} refers to missing {dep}")));
            }
            users.entry(dep).or_default().push(name);
        }
    }
    let mut order = Vec::new();
    while let Some(name) = ready.pop_first() {
        order.push(name);
        for user in users.remove(name).unwrap_or_default() {
            let count = pending.get_mut(user).expect("all users are declared");
            *count -= 1;
            if *count == 0 {
                ready.insert(user);
            }
        }
    }
    if order.len() != graph.len() {
        // A blocked node need not itself be in the cycle. Follow unresolved
        // edges until a node repeats to avoid blaming an innocent consumer.
        let mut path = Vec::new();
        let mut positions = BTreeMap::new();
        let mut name = *pending
            .iter()
            .find(|(_, n)| **n > 0)
            .expect("blocked nodes remain")
            .0;
        loop {
            if let Some(index) = positions.insert(name, path.len()) {
                path.push(name);
                return Err(graph[name].span.error("cycle", path[index..].join(" -> ")));
            }
            path.push(name);
            name = graph[name]
                .deps
                .iter()
                .find(|dep| pending[dep.as_str()] > 0)
                .expect("blocked node has a blocked input");
        }
    }
    Ok(order)
}

fn read(atom: &Atom, tables: &Tables, step: usize) -> Value {
    match atom {
        Atom::Literal(v) => *v,
        Atom::Name(n) if n == "step" => Value::Int(step as i64),
        Atom::Name(n) => tables[n][step],
    }
}

fn apply(op: &Op, a: Value, b: Value) -> Result<Value, (&'static str, String)> {
    if *op == Op::Eq && a.kind() == b.kind() {
        return Ok(Value::Bool(a == b));
    }
    let (Value::Int(x), Value::Int(y)) = (a, b) else {
        let expected = if *op == Op::Eq {
            "matching types"
        } else {
            "two i64 operands"
        };
        return Err((
            "type",
            format!("expected {expected}, got {} and {}", a.kind(), b.kind()),
        ));
    };
    let result = match op {
        Op::Add => x.checked_add(y),
        Op::Sub => x.checked_sub(y),
        Op::Mul => x.checked_mul(y),
        Op::Rem if y == 0 => return Err(("zero", "remainder by zero".into())),
        Op::Rem => x.checked_rem(y),
        Op::Lt => return Ok(Value::Bool(x < y)),
        Op::Eq => unreachable!("equal types handled above"),
    };
    result
        .map(Value::Int)
        .ok_or_else(|| ("overflow", "signed 64-bit overflow".into()))
}

pub(crate) fn evaluate(
    name: &str,
    binding: &Binding,
    tables: &Tables,
) -> Result<Table, Diagnostic> {
    let mut result = [Value::Int(0); STEPS];
    for (step, slot) in result.iter_mut().enumerate() {
        let left = read(&binding.expr.left, tables, step);
        *slot = match &binding.expr.binary {
            None => left,
            Some((op, right)) => {
                apply(op, left, read(right, tables, step)).map_err(|(code, message)| {
                    let mut error = binding.span.error(code, format!("{name}: {message}"));
                    if code != "type" {
                        error.step = Some(step);
                    }
                    error
                })?
            }
        };
    }
    Ok(result)
}
