# RustyTitan 🤠

*Give the compiler a seat at the table. Give it a drum machine small enough to understand.*

Titan is a tiny experimental language. RustyTitan is the Rust laboratory
where we ask how a compiler could help humans and agents reason together.
The first instrument is **Moon Boots**, a sixteen-step pattern. You can
propose a change, find the first beat it disturbs and ask for the calculation
behind that beat. Every proposal disappears after the reply.

## Two working experiments beyond the language

- **[Shuttle](docs/shuttle.md)** divides Rust files into item-sized work
  packets, checks concurrent proposals in separate Cargo builds and tests
  their merge. [See the phone measurements](experiments/shuttle.md).
- **[Backbeat](experiments/backbeat.md)** projects Titan velocity changes
  onto existing BangerLab scores. The Prism Relay experiment checks what
  actually changes in both the score and the rendered stems.

## Take it for a spin

From the project root, with an edition 2024 Rust toolchain and cached dependencies:

```sh
cargo build --release --locked --offline -j 2
./target/release/titan check examples/moon.ti
./target/release/titan run examples/moon.ti
./target/release/titan compare examples/moon.ti examples/twins.ti
./target/release/titan compare examples/moon.ti examples/waltz.ti
python3 examples/audition.py
```

On a fresh desktop, omit `--offline` to let Cargo fetch the locked crates.
Python is optional for the demonstration client and the measurement harness.
The compiler runs without a model, a network connection or a daemon.

[moon.ti](examples/moon.ti) fits on the back of a ticket.

```text
# Moon boots on a four-beat grid
period = 4
phase = step % period
kick = phase == 0
lantern = step < 8
main = kick
```

Read true as a kick. The disconnected lantern is a control.

```text
step      0123456789abcdef
moon      X...X...X...X...
twins     X...X...X...X...
waltz     X..X..X..X..X..X
             ^ first disagreement
```

| Proposal | Evaluated | Reused | Evidence |
| --- | ---: | ---: | --- |
| Rewrite 4 as 2 + 2 | 1 | 4 | All 16 outputs agree |
| Change 4 to 3 | 4 | 1 | Step 3 moves from false to true |

A successful comparison means both programs checked. **Read the witness**
before accepting a transformation. Agreement covers exactly the typed main
value at steps 0 through 15. A broken definition anywhere rejects a build.

## Choose a trail

| You want to… | Start here |
| --- | --- |
| Continue this session | [Handoff](HANDOFF.md) and [working agreements](AGENTS.md) |
| Write a program or decode an error | [Language notebook and glossary](docs/language.md) |
| Connect an agent | [Wire contract](docs/protocol.md) and [runnable client](examples/audition.py) |
| Inspect the reuse argument | [Architecture](docs/architecture.md) and [decision 1](docs/0001-finite-stage.md) |
| Challenge the numbers | [Fireflies report and raw data](experiments/README.md) |
| Pick an experiment | [Roadmap](docs/roadmap.md) |
| Trace influences | [Compiler systems](docs/prior-art.md), [languages](docs/languages.md), [repair and verification](docs/evidence.md) |

## Scope

Working today on the development phone: a standalone front end, finite
interpreter, immutable Rust library snapshots, JSON CLI and local stdio service.
The compiler reparses and schedules whole files. It selectively reuses value
tables. Native guest code, guest functions, built-in audio rendering, model
integration, formal proofs and on-disk Titan query caches are future work.
This is a local research project with publishing disabled in Cargo.
