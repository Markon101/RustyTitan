# Research queue

Proposals, in suggested order. Before changing the language, write down the
observation that would make the change a mistake.

## Implemented footholds

[Shuttle](shuttle.md) now supports concurrent **Rust** item replacements
and base, individual and combined Cargo checks. The equivalent typed Titan
editing interface remains open. [Backbeat](../experiments/backbeat.md) works
on existing saved scores. Live changes to audio kernels remain research.

## 1 · The Alibi

Can the step where a candidate first diverges, plus its base trace, improve
repair? Start with the [paired repair pilot](evidence.md). Keep the model,
tokenizer and tool allowance fixed. Supply identical visible tests. Compare
diagnostics alone, structured facts and a dependency path. Log wrong green
answers, tokens, wall time and hidden pass rates separately. Store minimal
failing source pairs with expected tables. If traces burn more context with
no improvement, keep them on demand. No model runs yet.

**A second challenge.** Two candidates can both preserve main while changing
the same private assumption. Make a pair that interferes only when combined.
For example, let x and y start at zero and main equal x times y. Set x to
one in one proposal and y to one in the other. Both pass individually.
The merge fails at step zero. A textual conflict detector misses this.
The [regression test](../tests/semantics.rs) now captures this. Merge automation remains open.

### Collaboration protocol to try

1. Any of Neon, Astra, Codex or Hermes can propose, critique or replay.
   Exchange the base digest, goal, observation domain, editable names, input
   reads, candidate text or patch, compiler revision and relevant test IDs.
   A model's explanation remains a hypothesis. Keep raw replies locally.
2. Use one immutable base. Independent processes can audition in parallel.
   Today's service serializes requests. Compare a bounded worker pool over
   shared immutable Rust snapshots with serial execution before adding it.
   Partition by dependency cones and avoid oversubscribing phone CPUs.
3. Let a future typed edit identify a binding and expected old expression.
   Resolve its exact byte span against the base, preserve adjacent comments,
   apply edits in descending byte order and reparse. Reject stale digests,
   ambiguous moves or a mismatch between intended and reconstructed IR.
4. Flag write/write overlap and changes to a peer's read set. Check joined
   downstream observations even for disjoint edits. Rebuild the merged text
   fresh and run selected tests plus independent full regressions. Keep
   promotion separate and explicit. A failure discards the overlay.
5. Save a compact local record of revisions, toolchain, assumptions, witness,
   replay commands and status. Retrieve larger artifacts by digest. A future
   shared cache needs schema checks, atomic insertion, size limits and a
   policy for untrusted entries. Keep secrets and model transcripts out of Git.

## 2 · Fireflies after dark

The [background pilot](../experiments/README.md) found an edit where reuse
was slower. Sweep graph width, depth, changed fraction and cancellation.
Compare fresh, current and lazily demanded root queries. Count work, p50,
p95, peak memory and bytes on the wire separately. Keep an explicit
whole-file check so a fast answer cannot hide a broken unused binding.

Introduce functions only when examples require parameters. Split queries
for signatures, bodies, effects, proofs, tests and generated objects.
Invalidate callers only for facts they actually read. Track inlining and
specialization dependencies. For a cross-session cache try canonical IR
plus dependency identities, compiler schema, target, features and arithmetic
policy. Measure load time against rebuilding. Keep source locations in a
separate revision map. Evaluate Salsa when handwritten invalidation starts
duplicating itself. If lookup costs more than checking, skip that cache.

## 3 · Quiet Allocator

Use a synthetic block mixer in this repository. BangerLab stays independent.
Prototype direct effects Alloc, Block, File, ForeignUnknown and State. Infer
transitive effects with a recorded call path. Test dispatch, handlers and
unknown external calls with the [negative controls](languages.md). Fail closed
on unknown effects in real-time paths. Allocation-free alone says nothing
about execution bounds, faults, locks, driver behavior or audible quality.

Explore borrowed buffers and a small C ABI via generated wrappers with
explicit lengths, alignments, ownership and status codes. Keep Rust hosts
safe at their public boundary. Defer foreign execution until lifetimes,
panic behavior and validation are specified. Compare a scalar Rust reference,
a lowered portable loop and a native backend on identical block sizes and
tails. Check output, inspect assembly for NEON, measure runtime separately
from compilation. Vary working set and stride to expose bandwidth limits.
Record migration, temperature and available power telemetry. Repeat on Linux.

## 4 · Ship of Theseus, in stereo

Start offline with a deterministic oscillator, envelope and one-pole filter.
An agent can propose a replacement, check effects, render the same note events
and compare samples, spectra and listener judgments. Include identical pairs,
silence, clicks, sustained notes and state continuity across a bar. Keep
reviewable files and record disagreement. A waveform metric cannot substitute
for listening.

For eventual hot replacement, build off the audio thread. Validate ABI,
state schema, effect summary and migration. Swap at a block boundary, retain
the old kernel until readers finish, reclaim it off-thread and rehearse a
rollback. Test worst-case transition cost, including any crossfade. Avoid
live playback until offline evidence and an explicit device session warrant it.
