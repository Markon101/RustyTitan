# Backbeat · Titan meets the Orbit lead

2026-12-28, Termux, SM-S938U. Tested the existing local BangerLab checkout
1266bec9554ceffd0231007e871102641e0d709a with its installed release binary.
The [score sweep](backbeat-scores.json) records binary and input hashes. We
did not rebuild BangerLab, so its source-to-binary provenance is unconfirmed.
No source, assets, playback settings or stored scores in that checkout changed.

## Observation contract

[Backbeat](../examples/backbeat/main.rs) is a Rust example using the compiler
library. It runs one pure Titan program once for 16 steps. An integer output
is an additive velocity delta in −126 through 126. Apply it at the original
note onset on exactly one named track. At 960 PPQ the bar width in ticks is
numerator × 3840 / denominator. Map each tick to the containing conductor bar,
then take floor(16 × ticks since bar start / bar width). A step is one
sixteenth **of the bar**, so 7/8 yields 210 ticks per step. Tempo changes
do not move ticks. A note held across a change retains its original gate.

Refuse booleans, missing or ambiguous targets, unsupported clocks, overflow
outside 1 through 127 and existing outputs. The adapter reads a subset of the
schema. BangerLab's analyze command owns full validation. Borrowing original
velocity tokens via [serde_json RawValue](https://docs.rs/serde_json/latest/serde_json/value/struct.RawValue.html)
lets the adapter splice only changed integers and preserve every other byte.
The raw_value feature is a dev dependency. No new runtime dependency.

## Replay

Run at the RustyTitan root, with an existing sibling BangerLab and saved scores.
The adapter's fourth argument is optional. Omit it for a read-only projection.

```sh
set -eu
cargo build --release --locked --offline --example backbeat -j 2
cargo test --locked --offline --example backbeat
T=target/release/examples/backbeat
B=../BangerLab/target/release/bangerlab
P=../BangerLab/runs/prism-relay/score.json
D=$(mktemp -d "$PWD/target/backbeat-XXXXXX")
"$B" analyze "$P" > "$D/before.json"
"$T" examples/backbeat/pulse.ti "$P" ribbon "$D/pulse.json"
"$B" analyze "$D/pulse.json" > "$D/after.json"
cmp "$D/before.json" "$D/after.json"
"$T" examples/backbeat/ghost.ti "$P" ribbon "$D/ghost.json"
cmp "$P" "$D/ghost.json"
"$T" examples/backbeat/ghost.ti "$P" answer
python3 experiments/backbeat.py ../BangerLab > "$D/sweep.json"
```

Optional full render pair, about 945 MiB with stems on this device:

```sh
"$B" render "$P" --rate 48000 --threads 2 --out "$D/original"
"$B" render "$D/pulse.json" --rate 48000 --threads 2 --out "$D/edited"
for version in original edited; do
  python3 ../BangerLab/scripts/verify-bundle.py "$D/$version"
done
for f in "$D"/original/stems/*; do
  cmp -s "$f" "$D/edited/stems/$(basename "$f")" || echo "changed $f"
done
```

## Evidence

- 157 saved score files, 133 distinct input digests, 12 schema 1 and 145
  schema 2. 113 had timing changes. The sweep selected the first nonempty
  track in each. All 157 pulse candidates passed BangerLab analysis and an
  independent Python rational-time reconstruction of every edited score.
  19,760 note visits including repeat scores. This covers one pattern and
  one track per file. Only the Prism Relay pair was rendered.
- Prism Relay, seed 8173. Pulse alternates +8, −4, −16 and −28. It changed
  225 ribbon velocities. First at tick 240, 81 became 77. All 36 off-grid
  onsets stayed put. The 177-note pilot on Gravity Assist also passed.
  A deliberate +126 failed at tick 240 without producing output. An existing
  output refused replacement. A flat program preserved the input bytes.
- A stronger control is [ghost](../examples/backbeat/ghost.ti). It differs
  from flat at step 15. Ribbon has no such onset, so its entire score stayed
  byte-identical. The same program changed 13 answer notes, first at tick
  68880. Reuse based on occupied steps must depend on the track, clock and
  onset set. Suppressing a control change for one score proves nothing about
  the next score.
- Both 48 kHz bundles passed verify-bundle.py (4097 sampled frames, MIDI
  structure and alignment). Each contained 5,138,528 stereo frames, ten stems,
  eleven MIDI tracks. Entire WAV files for nine other stems compared equal.
  Ribbon differed. The MIDI files had equal length with 225 changed bytes.
  BangerLab reported four pitches rounded and eight same-pitch gates trimmed
  in both MIDI exports. The score retains full tuning and duration.
- Original and edited master WAV SHA-256 respectively
  `a175605b96485a331fd4e796595f5e3ffc9521ca62f3208c1d09e9796ec93a82`
  and `28c9ab871b5f55097f9f18fe49df92a34cc9f4580a7ed06331949da1aa79a029`.

### Listening log

Agent review of stereo MP3 excerpts from 0–8 s and 30–40 s in both mixes
and 30–40 s in both isolated ribbon stems, unblinded. The high answering
notes and rolling low part are easy to follow in both mixes. I heard the
difference most clearly in isolation, where some short descending notes
recede against stronger entrances. The full mix difference was subtle.
No preference claim or further changes. Local 24-bit FLAC copies of both full
masters and the isolated excerpt pair are in ignored listening/Backbeat-01
under RustyTitan. Each decoded and had the expected frame count. Shared
Android Downloads was outside this session's writable roots.

## Research and limits

Read 2026-12-28. BangerLab's docs/MUSIC_REPRESENTATION.md and
crates/bangerlab/src/music.rs define Score::conductor and Score::validate.
render.rs converts note boundaries independently and passes velocity into
dsp.rs. main.rs calls score.validate for JSON analysis. A saved-score edit
cannot reproduce causal recomposition in Crosstalk. A later trial could
place a precomputed table at a musician's note emission boundary, with a
zero-delta deterministic replay control before measuring any feedback.

[Tidal's cycle model](https://tidalcycles.org/docs/reference/cycles/) suggests
relative phase for pattern control. We explicitly reset at each score bar.
[Tidal lists GPL-3.0](https://github.com/tidalcycles/Tidal). A possible future
host boundary is [CLAP events](https://raw.githubusercontent.com/free-audio/clap/main/include/clap/events.h).
Its note-on accepts zero velocity and exposes separate note expression events.
Translating BangerLab's integer domain requires an explicit mapping. [CLAP
lists MIT](https://github.com/free-audio/clap). No source from either was imported.
Backbeat performs host allocations and file I/O offline. It makes no callback
safety or native DSP claim.
