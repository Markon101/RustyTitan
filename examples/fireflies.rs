//! Fireflies measures both ways to compare identical revisions in one process.
use rusty_titan::{Program, Trial};
use serde_json::json;
use std::hint::black_box;
use std::time::Instant;

const BATCH: usize = 16;
const PAIRS: usize = 24;

fn timed(mut operation: impl FnMut() -> Trial) -> u128 {
    let start = Instant::now();
    for _ in 0..BATCH {
        black_box(operation());
    }
    start.elapsed().as_nanos()
}

fn sample(label: &str, base: &str, candidate: &str) {
    let program = Program::compile(base).unwrap();
    let cached = || program.trial(black_box(candidate)).unwrap();
    let fresh = || program.fresh_trial(black_box(candidate)).unwrap();
    let a = cached();
    let b = fresh();
    assert_eq!(a.witness, b.witness);
    assert_eq!(a.changed, b.changed);
    assert_eq!(a.affected, b.affected);
    assert_eq!(a.edited, b.edited);
    assert_eq!(a.evaluated.len() + a.reused, b.evaluated.len());
    let mut cached_ns = Vec::new();
    let mut fresh_ns = Vec::new();
    for i in 0..PAIRS {
        if i % 2 == 0 {
            cached_ns.push(timed(cached));
            fresh_ns.push(timed(fresh));
        } else {
            fresh_ns.push(timed(fresh));
            cached_ns.push(timed(cached));
        }
    }
    println!(
        "{}",
        json!({"label":label,"batch":BATCH,"cached_ns":cached_ns,
        "fresh_ns":fresh_ns,"definitions":program.definitions(),"reused":a.reused,
        "edited":a.edited,"changed_count":a.changed.len(),"witness":a.witness})
    );
}

fn main() {
    let moon = include_str!("moon.ti");
    sample("twins", moon, include_str!("twins.ti"));
    sample("waltz", moon, include_str!("waltz.ti"));
    let mut chain = String::from("x0 = step\nmain = x126\n");
    for i in 1..=126 {
        chain.push_str(&format!("x{i} = x{} + 1\n", i - 1));
    }
    sample(
        "tail",
        &chain,
        &chain.replace("main = x126", "main = x126 + 1"),
    );
    sample("root", &chain, &chain.replace("x0 = step", "x0 = step + 1"));
}
