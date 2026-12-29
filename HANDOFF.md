# RustyTitan · 2026-12-28

**Start here.** [Markon101/RustyTitan](https://github.com/Markon101/RustyTitan)
uses branch `main`. Package `rusty-titan`, library `rusty_titan`, executable `titan`.
Start with the [README](README.md) for a fresh clone and read
[AGENTS.md](AGENTS.md) before editing. Quick replay on the development phone:

```sh
cd ~/projects/RustyTitan
git status -sb
cargo build --release --locked --offline -j 2
python3 examples/audition.py
cargo test --locked --offline -j 2
```

## Latest work · start here for concurrency

```sh
cargo build --locked --offline --example rust_chunks -j 2
python3 tools/shuttle.py show 'src/lib.rs#Program::compare'
python3 tools/test_shuttle.py -v
```

- [Shuttle](docs/shuttle.md) has a runnable two-packet rehearsal.
  It handled two actual compiler patches in a368b99. A test demonstrates
  passing individual changes breaking their merge. Read the
  [scope and results](experiments/shuttle.md) before quoting any latency.
  Nine Python checks, 20 Rust target tests plus one doctest in each profile,
  formatting and Clippy passed. Keep trusted worker caches separate.
- [Backbeat](experiments/backbeat.md) validated edits on 157 saved score files.
  BangerLab stayed clean. The original development phone holds the local
  FLAC pair and Orbit excerpts under listening/Backbeat-01. Audio, scores
  and build outputs are excluded from the public checkout.
- Next compare joint-first scheduling with checking each candidate first on
  real conflicting requests. Measure time to first actionable failure and
  accepted changes per agent-hour. Keep an independent test oracle.

## First session evidence

- On this SM-S938U the release CLI checked, ran, inspected and compared
  [Moon Boots](examples/moon.ti). The stdio demo recovered a witness at
  step 3 and traced its inputs. The base stayed unchanged.
- 12 tests including a doctest passed in each profile. One test sweeps 960
  candidate cases. Formatting, Clippy with warnings denied and rustdoc with
  warnings denied passed. Independent Codex review compared 18 debug trials
  with fresh CLI inspections. It caught a non-UTF-8 argument panic and a
  size error masked by truncation inside an emoji. Both have regression tests.
- [Fireflies](experiments/README.md) records a short background run at
  fdce760, before the why query. The phone moved out of top-app after the
  initial inspection. Reuse lost on a root edit. No controlled foreground
  timings, power measurements, cross-platform tests, agent task scores,
  native guest code or audio quality claims.
- The source digest pins text. The cache is an in-process base only. The
  checker validates all definitions. Successful comparison covers main's
  typed values across 16 steps. See [protocol](docs/protocol.md).

## Parallel research track

Build the offline grader and decoys for [The Alibi](docs/evidence.md)
before involving a model. Use the two-edit interference case in
[semantic tests](tests/semantics.rs) as a control. A second contributor
can generate fan-out graphs for [Fireflies](docs/roadmap.md). Preserve the
fresh path. Keep real-time DSP integration on paper until an isolated block kernel
and its effect checks exist. No neighboring project needs to change.
