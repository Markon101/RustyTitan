# Shuttle · concurrent Rust edits

Give each agent a precise piece of code. Verify all proposals against the
same base. Keep a separate verdict for their combination.

This developer tool runs on a local Git checkout. It uses a Rust syntax
indexer, a Python coordinator, Git and Cargo. No model API or running server.
[Evidence and timing](../experiments/shuttle.md) · [research](concurrent-research.md)

## Quick tour

From RustyTitan with cached crates, Python 3.10+ on Linux or Termux and Rust
as tested in the [phone log](../experiments/README.md):

```sh
cargo build --offline --locked --example rust_chunks -j 2
python3 tools/shuttle.py index > target/items.json
python3 tools/shuttle.py show 'src/lib.rs#Program::compare'
python3 tools/test_shuttle.py -v
```

The last command includes a real Cargo failure that the coordinator must
catch. Each proposal makes one factor nonzero. Separately they preserve a
zero product. Joined, they break it. A passing Python suite means the
coordinator correctly refused the merge.

A larger read-only example uses a sibling checkout.

```sh
python3 tools/shuttle.py --root ../BangerLab --threads 8 index > target/band.json
python3 tools/shuttle.py --root ../BangerLab show 'crates/bangerlab/src/music.rs#Score::conductor'
```

## A complete two-worker rehearsal

Split once. Give each worker a separate file in the reported private directory.
The following scripted workers add harmless documentation to two methods.
Real workers should also receive the goal, permitted changes, assumptions,
constraints and acceptance tests. Share relevant context with show.

```sh
set -eu
python3 tools/shuttle.py dispatch 'src/lib.rs#Program::compile' 'src/lib.rs#Program::trial' > target/jobs.json
Q=$(python3 -c 'import json; print(json.load(open("target/jobs.json"))["out"])')
python3 - "$Q" <<'PY'
import json, pathlib, sys
for path in pathlib.Path(sys.argv[1]).glob('*.json'):
    packet = json.loads(path.read_text())
    edit = packet['changes'][0]
    edit['source'] = '/// This operation leaves the caller’s source untouched.\n    ' + edit['source']
    path.write_text(json.dumps(packet))
PY
python3 tools/shuttle.py preview "$Q"/*.json
python3 tools/shuttle.py verify "$Q"/*.json --jobs 2 --warm
```

Read the JSON reply. The out directory contains review.diff, plan.json,
report.json, source copies and raw Cargo logs. Inspect the diff. Before any
promotion rerun preview on the recorded plan to confirm the base still
matches and review the file digests. Use Git's apply check on the diff and
run the repository's independent acceptance checks. Shuttle has no apply
command. A nonzero exit, stale flag or missing verdict blocks acceptance.

## What the protocols mean

- Snapshot identity hashes a manifest of tracked paths, executable flags and
  SHA-256 of **working bytes**. It includes tracked uncommitted edits.
  Untracked files, external data, .git metadata and submodules are unsupported.
  Materialize only regular tracked files. The total cap is 32 MiB.
  The initial scan is not atomic. A scan after verification checks for drift.
- The Rust parser uses syn 2 and proc-macro2 byte ranges. Both are dev
  dependencies under MIT OR Apache-2.0. One process receives a file batch.
  Up to eight threads claim work by atomic counter and restore request order.
  Index scans all tracked .rs files. Other commands parse only relevant files
  while still pinning the full checkout. Use the emitted path#item labels.
  Repeated labels get @byteOffset within this base.
- A v1 packet holds base and a changes array. Each edit has a unique short id,
  chunk, exact replacement source including attributes and documentation,
  and reads, an array of other chunk labels the proposal relies on. Dispatch
  initializes reads empty. Have the worker declare assumptions explicitly.
  Collect only completed packets. An unchanged template is rejected.
- At most 64 edits per collection, 64 KiB per replacement and 8 MiB in plan
  files. No shared writes or declared cross-worker read/write conflicts.
  The planner applies replacements by original byte offset and reparses
  changed files. It requires the same names, kinds and shifted boundaries.
  No new top-level declarations, imports or renamed items in this prototype.
  Inline modules and traits are single items. Impl members are individually
  addressable for supported self types. No macro expansion or name resolution.
- Preview checks structure and returns verified=false. Verify runs trusted
  code. Default each mode checks base, each proposal alone, then the merged
  tree as separate jobs. Jobs may finish out of order. Joined mode
  (`--mode joined`) requests only base and merged, useful for interdependent
  changes. It gives no evidence about individual proposals. Identical trees
  share a result within a single run. Reused failures remain failures.
- A work queue feeds 1–4 build workers, default 2. Each owns a separate Cargo
  output and build directory. Cargo uses one build job per worker and one
  libtest thread. Limits are per invocation. Avoid launching multiple pools
  to bypass them. Metadata checks workspace and artifact paths. Each job
  uses locked offline workspace tests for all targets and doctests, default
  features, debug profile, with a 180 s timeout per Cargo command.
- Dependency artifacts can survive across jobs on one worker. Warm mode
  keeps them across runs in RustyTitan's target/shuttle-cache, namespaced
  by checkout and dependency declarations. Slots use advisory exclusive locks.
  Contention falls back to a private directory. Cargo validates dependency
  fingerprints. Local workspace packages are cleaned before reusing a target.
  No persistent green verdicts. Use self-contained workspace members and
  cached registry dependencies. Private build outputs are discarded after
  review. Snapshots and logs remain in the app-private temporary directory
  until cleanup. Budget for a full tree per distinct proposal and build space.
- Verification checks exit status, at least one observed passing test, passing
  libtest names per harness including multiplicity, and base drift. It
  normalizes doctest line numbers. A removed or renamed passing test blocks
  approval even if counts match. This parser expects the standard English
  libtest format. It cannot detect an emptied assertion with the same name,
  establish coverage of a cfg-disabled file, or prove semantic independence.

**Trusted local code only.** File copies isolate normal edits. Build scripts,
tests, procedural macros and Cargo configuration have the caller's permissions.
Offline Cargo resolution provides no execution sandbox. Never feed unreviewed
third-party patches to verify. Freeze the grader independently for agent studies.
