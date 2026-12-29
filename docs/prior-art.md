# Field guide · compilers that remember

Read 2026-12-28. Links are living primary documentation unless dated.
[Languages and effects](languages.md) and [synthesis and evidence](evidence.md)
cover the other two trails. The questions below are proposals. We have no
performance results for these external systems.

## What should survive an edit?

- Mokhov, Mitchell and Peyton Jones separate ordering work from deciding when
  it needs rebuilding in [Build Systems à la Carte, ICFP 2018](https://www.microsoft.com/en-us/research/publication/build-systems-la-carte/).
  Keep scheduling and reuse independently testable.
- The [rustc guide on red and green queries](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation-in-detail.html)
  describes stopping propagation when re-execution gives an equal answer.
  Titan can compare complete tables today. Later, a caller might depend only on
  a signature during checking but on an inlined body during code generation.
  [Rust MIR](https://rustc-dev-guide.rust-lang.org/mir/index.html) suggests adding
  a control-flow graph once branches and moves make straight-line graphs inadequate.
- [Salsa](https://salsa-rs.github.io/salsa/overview.html) supplies a Rust framework
  for incremental queries. [rust-analyzer's architecture](https://rust-analyzer.github.io/book/contributing/architecture.html)
  also treats broken source as a normal editing state. Hand-build one query first.
  Introduce a database when multiple queries share invalidation logic, then compare
  its memory retention against an immutable pair of snapshots.
- [Unison](https://www.unison-lang.org/docs/the-big-idea/) hashes syntax with
  dependency identities and stores names separately. A source digest in Titan
  detects stale text. It cannot recognize an equivalent rename or replace a
  cache key containing semantic version, dependencies and target options.

## What should survive a conversation?

- [Cargo's external tools interface](https://doc.rust-lang.org/cargo/reference/external-tools.html)
  exposes JSON messages one per line. Adopt a dedicated stdout stream.
  [LSP 3.17](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/)
  is a later editor boundary. Convert byte spans against the matching source
  revision and negotiated [position encoding](https://raw.githubusercontent.com/microsoft/language-server-protocol/gh-pages/_specifications/lsp/3.17/types/position.md).
  An emoji is a good reason to test this.
- [Hazel](https://hazel.org/) supports typed holes and execution during incomplete
  edits. Could an agent ask which values fit a hole and see which observers still
  have a complete dependency cone? Require fully closed programs for acceptance.

## When is native code worthwhile?

[Cranelift](https://cranelift.dev/) lists AArch64 and supports AOT and JIT.
Prototype object emission first, measuring compile latency and artifact size
on this Android host. Target support alone does not establish linker or
executable-memory compatibility. [LLVM ORC](https://llvm.org/docs/tutorial/BuildingAJIT1.html)
offers a more elaborate JIT path. [MLIR's design](https://mlir.llvm.org/docs/Rationale/Rationale/)
is interesting if audio graphs need domain operations preserved through several
lowerings. Each adds substantial build and integration work. A generated Rust
function or small bytecode interpreter would give us a simpler differential
reference. The [Android NDK Neon guide](https://developer.android.com/ndk/guides/cpu-arm-neon)
supports trying portable loops on ARM64 before intrinsics. Inspect assembly first.

## Reuse ledger

No external compiler implementation was imported. Check exact files and releases
before reuse. [Rust](https://rust-lang.org/policies/licenses/) generally offers
MIT or Apache-2.0, [Salsa](https://github.com/salsa-rs/salsa) lists both.
[Unison](https://raw.githubusercontent.com/unisonweb/unison/trunk/LICENSE)
has MIT-style terms with a separate BSD notice. [Cranelift codegen](https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/cranelift/codegen/Cargo.toml)
declares Apache-2.0 WITH LLVM-exception. The [LLVM policy](https://llvm.org/docs/DeveloperPolicy.html)
documents the transition and exceptions. Do not assume code terms cover papers,
specifications, training data or models.

Local Cargo metadata reports MIT OR Apache-2.0 for serde, serde_json and sha2.
The locked graph includes Unicode-3.0 obligations via unicode-ident. Review
transitive notices before distribution with `cargo metadata --locked --offline`.
RustyTitan has no project license yet. The dependency licenses above apply
to their respective components.
