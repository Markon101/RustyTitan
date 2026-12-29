# Shuttle flight log · 2026-12-28

Can we reduce time waiting for checks while keeping individual and
joint evidence distinct? Tested on the SM-S938U in Termux. This is a small
engineering scout. We did not measure model reasoning time, total task success,
energy or sustained throughput.

## Same work, different worker counts

[Raw launch samples and timings](shuttle-scout.json) at 2b1446f. Run from
RustyTitan after building the parser. The harness creates a disposable Git
library, 13 short functions and a product invariant. It proposes 12 disjoint
edits in one file, leaves the zero factor fixed and checks the same merged
file digest for all three arms.

```sh
cargo build --locked --offline --example rust_chunks
python3 experiments/shuttle_trial.py > target/shuttle-scout.json
```

| Evidence requested | Workers | Distinct trees | Elapsed |
| --- | ---: | ---: | ---: |
| Base, 12 solos, merge | 1 | 14 | 9.287 s |
| Base, 12 solos, merge | 4 | 14 | 2.595 s |
| Base and merge only | 2 | 2 | 0.957 s |

The first two paths performed the same checks. The last saved work by giving
up individual evidence. Each measurement wraps run_plan in monotonic time,
including assembly, reparse, queue, file copies, Cargo checks, logs, private
build cleanup and final drift scan. It excludes the initial index, generation,
terminal display and human review. There was one pass per arm in table order.
OS caches, launch sampling, CPU migration, frequency and thermal drift can
confound the result. Launch samples of cargo test saw top-app and some
foreground-boost in the serial run, top-app in the others, CPUs allowed 0–7.
No continuous child placement tracing. No sustained speedup claim.
Later revisions added test-name checks. Reproduce the historical numbers
against the recorded revision, or label new results with the new revision.

## RustyTitan checking itself

[Worker records](shuttle-workspace.json) preserve the observed monotonic
timestamps and verdicts with temporary path prefixes removed. These spans
run from the earliest worker start through the latest worker finish.
They exclude coordination outside the pool. Two workers throughout.

- review checked the base, separate changes to Program::compare and schedule,
  and the combination. All four passed 21 Rust cases each.
- first and second ran the same joined plan on the same snapshot during
  cache development. Worker spans were 25.059 s with new slots and 7.703 s
  using existing slots. Only the artifact state was intentionally varied.
  One pair, no cache flush or matched continuous placement. Two slots occupied
  about 307 MiB when sampled.
- last used separately dispatched packets for the formatted edits. Each
  snapshot passed 21 Rust cases. The reviewed diff was applied in a368b99.
  It avoids comparing unchanged names twice and rescanning the whole path
  at each step of cycle discovery. No speed claim for those algorithms.
- latest checked a documentation-only trial after adding the missing-test
  guard. A single edit and its merge were identical, so two trees sufficed.

The actual BangerLab checkout 1266bec produced identical one-thread and
eight-thread JSON indexes. 2,010 named chunks across 66 Rust files.
No BangerLab patch or Cargo rebuild was needed.

## Dead ends and next test

Standalone fixture crates under the repository target inherited the enclosing
Cargo workspace and failed metadata. Private system temporary directories
fixed discovery. Cleaning a newly created empty worker directory hit Cargo's
missing CACHEDIR.TAG guard. Let Cargo initialize new targets and clean only
on reuse. An attempt to test lost coverage by renaming a function failed at
the earlier syntax gate. Moving the substitution inside an inline module
exercised the intended evidence gate. Both layers matter.

Next alternate execution order across repeated trials, time queue delay
separately and include invalid edits, hidden failures and one slow crate.
Test whether scheduling the joint build earlier shortens time to the first
actionable counterexample. Compare total agent minutes and accepted changes,
with an independent grader, before claiming faster agent development.
