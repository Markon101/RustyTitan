# Working on RustyTitan

Start with [HANDOFF.md](HANDOFF.md), then run one example. Stay in this
repository. Neighboring Titan projects have different goals. Keep BangerLab,
audio assets, local model servers and unrelated processes untouched.
No publishing or remote creation without the owner's approval.

## Before changing behavior

- Check `pwd`, `git status -sb`, `git log -4 --oneline` and the relevant tests.
  Preserve untracked work. Use small local commits grouped by research question.
- Write down the claim, a counterexample that would refute it and an oracle.
  Prefer a failing regression first. Keep the deterministic, model-free path.
- Source text is authoritative. Treat a proposed patch like any other input.
  A passing trial only covers its stated observation. Compare optimized
  answers to fresh ones, including unreachable definitions and errors.
- Public APIs need docs. Keep protocol changes synchronized with
  [the contract](docs/protocol.md), real pipe tests and the demonstration client.
  Preserve stable error codes and deterministic ordering. Record breaking
  changes explicitly. Keep stdout machine-readable.
- Prefer safe Rust. Unsafe code is forbidden in this package. Explain new
  dependencies and license implications. Commit Cargo.lock. Keep experimental
  paths selectable and document rejected approaches.

## Local verification

```sh
cargo fmt --all -- --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline -j 2 --all-targets
cargo test --locked --offline -j 2 --doc
cargo test --locked --offline --release -j 2 --all-targets
cargo test --locked --offline --release -j 2 --doc
cargo build --locked --offline --example rust_chunks -j 2
python3 tools/test_shuttle.py -v
cargo build --locked --offline --release -j 2
python3 examples/audition.py
git diff --check
```

Use the active Cargo target directory if overridden. On this phone the cache
was populated during the first session. Desktop builders may need a fetch.
Keep build artifacts under target. Use the Rust tests for ordinary changes.
Run measurements separately under suitable conditions, respecting any hold.
Check available memory, disk, foreground, effective CPUs and competing work.
Don't change priority or terminate processes to improve a result.

## Concurrent edits

See [Shuttle](docs/shuttle.md) before splitting a task. Use named packets,
pin a common base, declare cross-item reads and review the resulting patch.
Use each mode when individual pass/fail evidence matters. Keep the merged
check. Treat native Cargo verification as trusted execution. Never infer
coverage from a passing test name. Keep local score derivatives and audio
out of Git. The [Backbeat](experiments/backbeat.md) example reads a sibling
score and writes only to a fresh destination you specify.

## Evidence etiquette

Record revision and dirty state, commands, limits, device state, raw samples,
control, failures and interpretation. Retain old results. Distinguish fresh
processes, warm queries, analysis, rendering and generated code execution.
Keep measurements separate from predictions. For agent studies log the
grader and accepted events separately from narration. Keep private inputs,
credentials and raw conversations out of the repository. Update the handoff
when a working path, important limitation or next decision changes.
