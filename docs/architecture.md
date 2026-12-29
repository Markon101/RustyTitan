# Architecture · snapshots and small witnesses

**Implemented** at protocol v1. [Why standalone?](0001-finite-stage.md)
The Rust workspace has one package with a library and a binary. Splitting them
into crates would currently give the build more work without separating any
additional concerns.

```text
UTF-8 source ── parse ──> bindings, byte spans, direct dependencies
                               │
                           schedule ──> deterministic order or graph error
                               │
old expression + inputs ──> reuse? ── no ──> evaluate all 16 steps
                               │ yes                    │
                             copy ──────────────────────┘
                               ↓
                       immutable snapshot ──> run / inspect / why
                               │
                 original + candidate ──> diff + witness
```

1. [syntax.rs](../src/syntax.rs) reads one binding per line. The graph is a
   shallow expression IR with named edges. Locations live outside expression
   equality. Literal spellings normalize through parsing.
2. [eval.rs](../src/eval.rs) checks references and runs Kahn's algorithm with
   ordered sets. Duplicate inputs count once. A blocked user might be innocent.
   Follow pending edges to a repetition to report an actual cycle. All paths
   are iterative. Each evaluated binding gets a complete tagged table.
3. [lib.rs](../src/lib.rs) owns snapshots, reuse, explanation and comparison.
   The graph plus tables supply type information after checking. A reverse
   topological pass builds a single-step explanation, then reverses the rows
   for reading. The expression graph alone is untyped. No separate lowering.
4. [main.rs](../src/main.rs) handles bounded file reads, JSON envelopes,
   stale-base detection and pipe recovery. There is no ambient compiler state.

## Why copying a table is legitimate here

Assume a successful base and a candidate with a valid schedule. At a given
binding all its new inputs already have correct tables by induction. If the
prior expression compares equal, it refers to the same inputs. The base was
checked, so those inputs must also exist there. Check equality of every
direct typed table, including tags. Literals and the built-in step have fixed
meanings. Each operator is deterministic and pure. Its output and any failure
can depend only on those inputs. Thus the old successful table is a valid
answer. Otherwise recompute and propagate the first error.

This argument would fail with an untracked clock, a changed overflow policy
or mutable state. A different backend must validate its own semantics.
[Tests](../tests/semantics.rs) exercise cancellation in a diamond. A generated
matrix in the library compares the full table map or diagnostic on 960 cases
against a build with reuse disabled. The two paths share a parser and evaluator.
The handwritten rhythm oracle and independent CLI checks address different risks.

## Where time and space go

Both revisions fit in memory. For V bindings and E unique edges, parsing
scans text and builds ordered maps. Normal scheduling and impact propagation
use approximately O((V + E) log V) ordered operations with bounded names.
The cycle diagnostic keeps an ordered map of first visits to avoid rescanning the path.
Tables cost O(16V) tagged values. A trial still hashes the text, parses every
line, validates edges, checks inputs, constructs a second snapshot, computes
ordered differences and drops that snapshot. Copying a table also costs work.
The [first measurements](../experiments/README.md) include these costs.

This is selective **evaluation** within a process. There is no incremental
parser or disk cache. run reads a completed table. why filters a graph that
was already checked. A trial does not undo I/O because the guest has no I/O
operations. Host parsing, evaluation and JSON serialization allocate.

## Trust boundary

Only source declares behavior. SHA-256 identifies exact bytes for a session,
including comments. Name identifies a binding only in its file. The identifier
is stable under unrelated edits and line moves. No persistent rename identity
is inferred. Program checks speak for this interpreter on one closed domain.
A witness demonstrates one difference. Matching main does not guarantee
matching internals, intent, latency or behavior outside the domain.
