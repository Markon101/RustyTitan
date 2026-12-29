//! Semantic contract and regression tests.
use rusty_titan::{MAX_BYTES, Program, Value, Witness};
use std::collections::BTreeSet;

const MOON: &str = include_str!("../examples/moon.ti");

fn names(input: &[&str]) -> BTreeSet<String> {
    input.iter().map(|s| s.to_string()).collect()
}

#[test]
fn a_beat_is_a_witness() {
    let moon = Program::compile(MOON).unwrap();
    for (step, value) in moon.output().iter().enumerate() {
        assert_eq!(*value, Value::Bool(step % 4 == 0));
    }
    let trial = moon.trial(include_str!("../examples/waltz.ti")).unwrap();
    assert_eq!(trial.edited, names(&["period"]));
    assert_eq!(trial.affected, names(&["period", "phase", "kick", "main"]));
    assert_eq!(trial.changed, trial.affected);
    assert_eq!(trial.evaluated, trial.changed);
    assert_eq!(trial.reused, 1);
    assert_eq!(
        trial.witness,
        Some(Witness {
            step: 3,
            before: Value::Bool(false),
            after: Value::Bool(true)
        })
    );
    let twins = moon.trial(include_str!("../examples/twins.ti")).unwrap();
    assert_eq!(twins.affected, trial.affected);
    assert_eq!(twins.evaluated, twins.edited);
    assert_eq!(twins.reused, 4);
    assert!(twins.changed.is_empty());
    assert!(twins.witness.is_none());
}

#[test]
fn diamond_stops_when_its_inputs_cancel() {
    let source = "main = sum\nsum = a + b\na = n + n\nb = -2 * n\nn = step\nspare = 7";
    let p = Program::compile(source).unwrap();
    let t = p.trial(&source.replace("n = step", "n = 8")).unwrap();
    assert_eq!(t.evaluated, names(&["n", "a", "b", "sum"]));
    assert_eq!(t.changed, names(&["n", "a", "b"]));
    assert!(t.affected.contains("main"));
    assert!(t.witness.is_none());
    let t = p.trial("main = zero\nzero = 0").unwrap();
    assert_eq!(t.changed, names(&["a", "b", "n", "sum", "spare", "zero"]));
    assert!(t.edited.contains("main"));
    assert_eq!(t.reused, 0);
    assert!(t.witness.is_none());
}

#[test]
fn trivia_moves_spans_without_triggering_evaluation() {
    let base = Program::compile("main = 2").unwrap();
    let t = base.trial("# 🥁\r\n  main  = 02 # hi").unwrap();
    assert_ne!(t.candidate, base.revision());
    assert!(t.edited.is_empty() && t.evaluated.is_empty());
    let source = "# 🥁\r\n  main = 1 + true  # broken";
    let error = base.trial(source).unwrap_err();
    let span = error.span.unwrap();
    assert_eq!(&source[span.start..span.end], "main = 1 + true");
    assert_eq!(error.code, "type");
}

#[test]
fn no_dead_code_amnesty_or_wraparound() {
    for (source, code, step) in [
        (
            "bad = 9223372036854775807 + step\nmain = 0",
            "overflow",
            Some(1),
        ),
        ("main = -9223372036854775808 % -1", "overflow", Some(0)),
        ("d = 6 - step\nmain = 1 % d", "zero", Some(6)),
        ("main = 0 == false", "type", None),
        ("main = main", "cycle", None),
        ("main = 1\nz = y\ny = z", "cycle", None),
        ("main = 1\nx = missing", "unknown", None),
        ("main = 2\nmain = 3", "duplicate", None),
        ("step = 2\nmain = step", "name", None),
        ("main = 9223372036854775808", "integer", None),
        ("main = 3 + 2 + 1", "syntax", None),
        ("# alone", "entry", None),
    ] {
        let e = Program::compile(source).unwrap_err();
        assert_eq!((e.code, e.step), (code, step), "{source}");
    }
    let e = Program::compile("main = a\na = x\nx = y\ny = x").unwrap_err();
    assert_eq!(e.message, "x -> y -> x");
    assert_eq!(
        Program::compile("main = -5 % 3").unwrap().output()[0],
        Value::Int(-2)
    );
}

#[test]
fn long_chains_are_iterative_and_bounded() {
    let mut source = String::from("x0 = 0\nmain = x510\n");
    for i in 1..=510 {
        source.push_str(&format!("x{i} = x{} + 1\n", i - 1));
    }
    assert_eq!(
        Program::compile(&source).unwrap().output()[0],
        Value::Int(510)
    );
    source.push_str("last = main");
    assert_eq!(Program::compile(&source).unwrap_err().code, "size");
    assert_eq!(
        Program::compile(&" ".repeat(MAX_BYTES + 1))
            .unwrap_err()
            .code,
        "size"
    );
}

#[test]
fn disjoint_edits_can_interfere_at_a_shared_observer() {
    // Each proposal preserves main on its own. Accepting two green trials
    // without rechecking their union would miss this interaction.
    let base = Program::compile("x = 0\ny = 0\nmain = x * y").unwrap();
    let a = base.trial("x = 1\ny = 0\nmain = x * y").unwrap();
    let b = base.trial("x = 0\ny = 1\nmain = x * y").unwrap();
    assert!(a.witness.is_none() && b.witness.is_none());
    assert!(a.edited.is_disjoint(&b.edited));
    assert!(!a.affected.is_disjoint(&b.affected));
    let merged = base.fresh_trial("x = 1\ny = 1\nmain = x * y").unwrap();
    assert_eq!(
        merged.witness,
        Some(Witness {
            step: 0,
            before: Value::Int(0),
            after: Value::Int(1)
        })
    );
}
