# Many hands, one green build

Research notebook · 2026-12-28. All links consulted that day. Findings below
come from the cited projects and papers. The scheduling policy and study are
proposals. No local throughput result or agent trial is implied.

## What makes a team faster?

Two studies ask different questions.

* [Geng and Neubig, CAID, July 2026 revision](https://arxiv.org/html/2603.21489v2)
  gave a manager one goal, isolated the workers and tested integrated changes.
  They report improved success on Commit0 and PaperBench. Section 6 reports
  higher API costs and little wall-time reduction. Sequential integration
  remained expensive.
* [Mediratta et al., ParallACT, October 2026](https://arxiv.org/html/2611.00314v1)
  gave two agents independent requests. The single agent who saw both requests
  had an advantage, especially on incompatible requirements. Communication
  recovered only part of the gap. The authors deliberately selected tasks
  requiring coordination, so their failure rate cannot tell us how often
  arbitrary edits conflict.

**Hypothesis.** With many proposals, the scarce resource may be the queue of
combined changes awaiting verification. First vary the number of agents
without increasing the number of compilers. Time the queue.

## Keep four kinds of state apart

| State | Documented behavior | Proposed RustyTitan policy |
| --- | --- | --- |
| Source | [Git worktrees](https://git-scm.com/docs/git-worktree) have separate indexes and HEADs but share most repository data, including branch refs. | Pin a commit and explicit overlay digest. A detached worktree starts at the commit and omits uncommitted files. Use one private checkout per active verification worker. Keep queued proposals as patches. |
| Packages | Cargo [coordinates package cache access](https://doc.rust-lang.org/nightly/nightly-rustc/cargo/util/cache_lock/index.html) with distinct locks for downloads, reads and mutation. | Warm the trusted package cache once. Use `--locked --offline` with available inputs. A lockfile pins resolution. It confers no execution isolation. |
| Outputs | Cargo separates [final artifacts and intermediates](https://doc.rust-lang.org/cargo/reference/build-cache.html), including incremental data. [Directory locks can block](https://doc.rust-lang.org/stable/nightly-rustc/src/cargo/compiler/layout.rs.html). Lock granularity is an implementation detail. | Give each active worker its own `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR`. Reuse them serially within a worker and account for disk growth. Measure contention before trying shared outputs. Never unlink a live lock. |
| Evidence | A Rust item name can occur in multiple implementations or conditional branches. [The syntax index](../examples/rust_chunks.rs) records original byte ranges. | Pin the file digest, byte range and expected old bytes. Reparse the result. Recheck the joined tree even when edits are disjoint. Key results by the whole input, checker, toolchain, target, features, flags and test selection. |

A worktree is a convenience for trusted edits. Build scripts, procedural
macros and tests can execute code with the worker's access. Treat untrusted
execution as a separate containment problem.

## Schedule checks, then verify the join

* [Cargo's jobserver](https://doc.rust-lang.org/cargo/reference/build-scripts.html#jobserver)
  coordinates participating build processes. Separate top-level launches
  can each request their own budget. [LLVM can process codegen units in
  parallel](https://doc.rust-lang.org/rustc/codegen-options/index.html#codegen-units).
  Changing their count can also affect generated code. Hold it fixed.
* [Cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html) and
  [libtest](https://doc.rust-lang.org/rustc/tests/index.html#test-threads)
  have separate controls. Start a phone pilot with one build worker and
  `cargo test --locked --offline -j 1 -- --test-threads=1`. This limits
  build jobs and harness threads. Spawned children and doctest compilation
  can still add work. Record actual concurrency and give each test private
  temporary files.
* [Cargo check](https://doc.rust-lang.org/cargo/commands/cargo-check.html)
  can miss code generation errors. Put focused tests first, then run the
  [repository checks](../AGENTS.md) on the merged candidate with a frozen
  grader. Include tests for changed examples explicitly. Record zero matches,
  timeouts and stale revisions as distinct incomplete outcomes.
* [Hundsdorfer, Würsching and Pretschner, RustyRTS, ICST 2025](https://conf.researchr.org/details/icst-2025/icst-2025-papers/30/RustyRTS-Regression-Test-Selection-for-Rust)
  evaluated module selection, static dependencies and dynamic traces. All
  three missed some failures on mutations. Use dependencies to order tests.
  Compare against all tests on the same candidate and count missed failures.
  Widen immediately on changes to a manifest, build script, macro, feature
  or shared fixture, or if dependency information is incomplete.
* For a future Rust worker queue, model two workers finishing out of order
  with [Loom](https://github.com/tokio-rs/loom). Assert that stale results
  never replace newer decisions. Loom documents missing executions and
  possible false alarms. Separately try [Kani's loop bounds](https://model-checking.github.io/kani/tutorial-loop-unwinding.html)
  for a tiny deterministic patch validator. Report assumptions and failed
  unwinding checks. Neither tool's availability on Termux has been established.

## Proposed experiment · Soundcheck at rush hour

Replay identical frozen patches in fixed and reversed completion order.
Include disjoint edits, overlapping byte ranges, stale bases, broken unused
items and the [two-green-edits regression](../tests/semantics.rs). Add a
three-way trap with `main = x * y * z`. Start at zero for all three names.
Each proposal sets one to one. Every pair preserves zero. The triple fails.

Compare serial verification with a bounded two-worker queue and then with
dependency-prioritized tests. Hold the full acceptance suite constant.
Measure correct joins per minute, time to first useful failure, p95 queue
wait, lock waits where observable, memory, disk and false accepts separately.
A single incorrect acceptance disqualifies that policy. Preserve the raw
arrival order, inputs, outcomes and failed jobs. Count cancelled work.

Only then compare one agent given the whole task with independent workers
and with workers given a shared interface contract. Match total tool and
token budgets across arms, include coordination and retries, rotate task
order, grade hidden requirements on the final tree and score explicit
escalation separately for genuinely contradictory goals. Queue throughput
alone says nothing about the quality of generated patches.

## Reuse notes

[Git](https://github.com/git/git) reports GPLv2 with compatible components.
[Rust](https://github.com/rust-lang/rust), [Cargo](https://github.com/rust-lang/cargo)
and [Kani](https://github.com/model-checking/kani) primarily list MIT and
Apache-2.0, with separate notices for some components.
[Loom](https://github.com/tokio-rs/loom) lists MIT and
[RustyRTS](https://github.com/tum-i4/rustyrts) Apache-2.0. No external code
or datasets were added here. Check exact revisions and benchmark terms
before reuse.
