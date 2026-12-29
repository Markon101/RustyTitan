# RustyTitan · 2026-12-28

**Start here.** Local repository at `~/projects/RustyTitan`, branch main.
Package rusty-titan, library rusty_titan, executable titan. No remote.
Read [AGENTS.md](AGENTS.md) and [the README](README.md). Quick replay from Termux:

```sh
cd ~/projects/RustyTitan
git status -sb
cargo build --release --locked --offline -j 2
python3 examples/audition.py
cargo test --locked --offline -j 2
```

## What to trust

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

## Best next hour

Build the offline grader and decoys for [The Alibi](docs/evidence.md)
before involving a model. Use the two-edit interference case in
[semantic tests](tests/semantics.rs) as a control. A second contributor
can generate fan-out graphs for [Fireflies](docs/roadmap.md). Preserve the
fresh path. Keep audio integration on paper until an isolated block kernel
and its effect checks exist. No neighboring project needs to change.
