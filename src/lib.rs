//! RustyTitan checks every step of a finite program.
//!
//! ```
//! use rusty_titan::Program;
//! let base = Program::compile("period = 4\nmain = step % period")?;
//! let trial = base.trial("period = 8\nmain = step % period")?;
//! assert_eq!(trial.witness.unwrap().step, 4);
//! # Ok::<(), rusty_titan::Diagnostic>(())
//! ```
mod eval;
mod syntax;

use eval::Tables;
use serde::Serialize;
use serde_json::{Value as Json, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use syntax::Graph;
pub use syntax::Value;

/// Number of observations in a complete table.
pub const STEPS: usize = 16;
/// File size cap in bytes, including comments.
pub const MAX_BYTES: usize = 65536;

/// Half-open UTF-8 byte range of the offending binding.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub struct Span {
    /// First byte.
    pub start: usize,
    /// One past the last byte.
    pub end: usize,
}

impl Span {
    fn error(self, code: &'static str, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            span: Some(self),
            ..Diagnostic::new(code, message)
        }
    }
}

/// The first error under deterministic parsing, scheduling and evaluation.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Diagnostic {
    /// Machine-readable category.
    pub code: &'static str,
    /// Explanation for the author.
    pub message: String,
    /// Binding range, absent for file-level failures.
    pub span: Option<Span>,
    /// First failing input for arithmetic errors.
    pub step: Option<usize>,
}

impl Diagnostic {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            span: None,
            step: None,
        }
    }
}

/// A fully checked immutable snapshot.
#[derive(Debug)]
pub struct Program {
    revision: String,
    graph: Graph,
    tables: Tables,
    order: Vec<String>,
}

/// First differing output in ascending step order.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Witness {
    /// Input in 0..16.
    pub step: usize,
    /// Original main value.
    pub before: Value,
    /// Candidate main value.
    pub after: Value,
}

/// A successful comparison. Each set includes names in lexical order.
#[derive(Debug, Serialize)]
pub struct Trial {
    /// SHA-256 of candidate text, including trivia.
    pub candidate: String,
    /// Added, removed or structurally edited bindings.
    pub edited: BTreeSet<String>,
    /// Edits plus possible transitive users.
    pub affected: BTreeSet<String>,
    /// Bindings whose tables were actually computed.
    pub evaluated: BTreeSet<String>,
    /// Number of copied tables.
    pub reused: usize,
    /// Names whose table or presence changed.
    pub changed: BTreeSet<String>,
    /// Absent exactly when main agrees across the entire domain.
    pub witness: Option<Witness>,
}

impl Program {
    /// Check all definitions without consulting a prior revision.
    pub fn compile(source: &str) -> Result<Self, Diagnostic> {
        Self::build(source, None).map(|(program, _)| program)
    }

    fn build(source: &str, base: Option<&Self>) -> Result<(Self, BTreeSet<String>), Diagnostic> {
        let graph = syntax::parse(source)?;
        let mut tables = Tables::new();
        let mut evaluated = BTreeSet::new();
        let order = eval::schedule(&graph)?
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        for name in &order {
            let binding = &graph[name];
            // All direct inputs are complete. In this pure, fixed domain, an
            // unchanged expression cannot observe more than these typed tables.
            let cached = base.filter(|old| {
                old.graph.get(name).is_some_and(|b| b.expr == binding.expr)
                    && binding.deps.iter().all(|d| old.tables[d] == tables[d])
            });
            let table = if let Some(old) = cached {
                old.tables[name]
            } else {
                evaluated.insert(name.to_owned());
                eval::evaluate(name, binding, &tables)?
            };
            tables.insert(name.to_owned(), table);
        }
        let revision = format!("{:x}", Sha256::digest(source));
        Ok((
            Self {
                revision,
                graph,
                tables,
                order,
            },
            evaluated,
        ))
    }

    /// Exact source identity. Comments and line endings matter.
    pub fn revision(&self) -> &str {
        &self.revision
    }

    /// Output for every step, from 0 through 15.
    pub fn output(&self) -> &[Value; STEPS] {
        &self.tables["main"]
    }

    /// Number of checked user definitions, including main.
    pub fn definitions(&self) -> usize {
        self.graph.len()
    }

    /// Export the typed graph, including all observations and definition spans.
    pub fn inspect(&self) -> Json {
        Json::Object(
            self.graph
                .iter()
                .map(|(name, binding)| {
                    let table = &self.tables[name];
                    (
                        name.clone(),
                        json!({"binding":binding,"type":table[0].kind(),"values":table}),
                    )
                })
                .collect(),
        )
    }

    /// Explain a single observation in dependency order. Unrelated definitions
    /// and observations at other steps are left out of the reply.
    pub fn why(&self, root: &str, step: usize) -> Result<Json, Diagnostic> {
        if step >= STEPS {
            return Err(Diagnostic::new("step", "expected a step from 0 through 15"));
        }
        if !self.graph.contains_key(root) {
            return Err(Diagnostic::new(
                "unknown",
                "no such definition in this base",
            ));
        }
        // Every user comes after its inputs. In reverse, all users have
        // nominated their inputs before we decide whether to emit a row.
        let mut needed = BTreeSet::from([root]);
        let mut rows = Vec::new();
        for name in self.order.iter().rev() {
            if needed.contains(name.as_str()) {
                let binding = &self.graph[name];
                needed.extend(binding.deps.iter().map(String::as_str));
                rows.push(json!({
                    "name": name, "expr": binding.expr, "value": self.tables[name][step]
                }));
            }
        }
        rows.reverse();
        Ok(json!({"step":step, "rows":rows}))
    }

    /// Check a full replacement against this snapshot, leaving it intact.
    pub fn trial(&self, source: &str) -> Result<Trial, Diagnostic> {
        self.compare(source, Some(self))
    }

    /// Run the same comparison with table reuse disabled for differential tests.
    pub fn fresh_trial(&self, source: &str) -> Result<Trial, Diagnostic> {
        self.compare(source, None)
    }

    fn compare(&self, source: &str, cache: Option<&Self>) -> Result<Trial, Diagnostic> {
        let (next, evaluated) = Self::build(source, cache)?;
        // Common bindings need a single structural and table comparison.
        let added = next
            .graph
            .keys()
            .filter(|name| !self.graph.contains_key(*name));
        let names = self.graph.keys().chain(added);
        let mut edited = BTreeSet::new();
        let mut changed = BTreeSet::new();
        for name in names {
            if self.graph.get(name).map(|b| &b.expr) != next.graph.get(name).map(|b| &b.expr) {
                edited.insert(name.clone());
            }
            if self.tables.get(name) != next.tables.get(name) {
                changed.insert(name.clone());
            }
        }
        let mut affected = edited.clone();
        // Include former users even when a rewritten edge has disappeared.
        for snapshot in [self, &next] {
            for name in &snapshot.order {
                if !snapshot.graph[name].deps.is_disjoint(&affected) {
                    affected.insert(name.to_owned());
                }
            }
        }
        let witness = self
            .output()
            .iter()
            .zip(next.output())
            .enumerate()
            .find_map(|(step, (&before, &after))| {
                (before != after).then_some(Witness {
                    step,
                    before,
                    after,
                })
            });
        Ok(Trial {
            reused: next.tables.len() - evaluated.len(),
            candidate: next.revision,
            edited,
            affected,
            evaluated,
            changed,
            witness,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_cached_tables_match_fresh_builds() {
        // Exhaust a small edit space, including invalid edits and changes of
        // type. Compare every table, even those the output cannot observe.
        let seeds = ["step", "1", "false", "step % 3"];
        let edits = [
            "step",
            "0",
            "true",
            "step - 5",
            "missing",
            "a",
            "-1",
            "9223372036854775807",
        ];
        for seed in seeds {
            let base =
                Program::compile(&format!("a = {seed}\nb = a\nmain = b == a\nx = 7")).unwrap();
            for edit in edits {
                for op in ["+", "-", "*", "%", "==", "<"] {
                    for rhs in ["step", "a", "true", "1", "x"] {
                        let text = format!("a = {edit}\nb = a {op} {rhs}\nmain = b == a\nx = 7");
                        let cached = Program::build(&text, Some(&base)).map(|(p, _)| p.tables);
                        let fresh = Program::compile(&text).map(|p| p.tables);
                        assert_eq!(cached, fresh, "{text}");
                    }
                }
            }
        }
    }
}
