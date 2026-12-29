# Which language ideas would change an agent's next move?

Sources consulted 2026-12-28. This is a reading notebook. We did not run
these compilers. Repository licenses below describe the cited projects as
observed, with no assumptions about bundled dependencies, papers or images.
Recheck at a pinned revision before importing code. The experiments are proposals.

## Blood has a namesake

[Anomaly's Blood](https://github.com/anomalyco/blood) (MIT) is the likely
reference given the emphasis on agents. Its pre-alpha README describes
incremental checks, skipping unaffected tests, substitutable services such as
clocks, and shrinking generated failures. The authors flag gaps in ownership
checking. Their performance claims need independent replication. Even the
[Android ARM64 target](https://github.com/anomalyco/blood/blob/dev/docs/targets.md)
is listed for cross-compilation with the NDK. That leaves hosting the compiler
in Termux an open question.

The most interesting artifact is the [guide for agents](https://github.com/anomalyco/blood/blob/dev/skills/blood/SKILL.md).
It offers a dependency map, compact or JSON output and test replay. It also
warns that testing reached code can miss an untested entry point. A green
signal needs a scope.

**Experiment — The Missing Drummer.** Break an uncalled definition, then
request a test of a different one. Have agents decide if the whole module
can ship. Compare a bare success flag with a report naming the roots checked,
tests executed, results reused and obligations outstanding. Count incorrect
approvals and follow-up requests. Hold the tested code and tool budget fixed.

[The separate jkindrix/blood project](https://github.com/jkindrix/blood)
(MIT or Apache-2.0) explores generational references, affine and linear types,
algebraic effects and definitions identified by content. Its status table
distinguishes implementation stages. Keep these ideas attributed separately
when comparing cache keys or memory models.

## Could this audio callback allocate?

* [Zig](https://ziglang.org/learn/overview/) describes passing allocators to
  allocating library functions. Its [reference](https://ziglang.org/documentation/master/)
  also makes compile-time parameters the mechanism for generics. This puts a
  resource decision in view at a call site. Query specialized bodies too,
  since a type argument can change the path taken. The [former GitHub
  project](https://github.com/ziglang/zig) lists MIT and points to Codeberg.
* [Odin's implicit context](https://odin-lang.org/docs/overview/#implicit-context-system)
  lets a scope replace its general and temporary allocators. That makes a
  tracking allocator attractive for tests. A human reading a call in isolation
  needs help finding the chosen allocator. [Odin lists zlib](https://github.com/odin-lang/Odin).
* [Swift SE-0377](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0377-parameter-ownership-modifiers.md)
  (implemented in Swift 5.9) gives immutable parameters explicit borrowing and
  consuming conventions that restrict implicit copies. For RustyTitan, show the
  first use after a move alongside the transfer site. Count unwanted copies
  separately from rejected programs. [Swift's license](https://github.com/swiftlang/swift/blob/main/LICENSE.txt)
  is Apache-2.0 with a runtime library exception.
* In [Koka, Daan Leijen, 2014](https://arxiv.org/abs/1406.2061), row-polymorphic
  effects support inference and a semantic result about the absence of
  unhandled exceptions. [Koka's compiler](https://github.com/koka-lang/koka)
  also supports effect handlers that let user code interpret operations.
  [License](https://github.com/koka-lang/koka/blob/master/LICENSE) is Apache-2.0.
  A handler can satisfy a service request and still allocate or wait.
  A real-time analysis must account for the handler's implementation too.

**Experiment — The Quiet Allocator.** Give a mixer two implementations of a
scratch-buffer service, a fixed buffer and a growing arena. Start with a
closed call graph. Union each function's direct effects with its callees'
effects, retaining one path per effect. Have an unknown foreign call block
certification. Change only the service binding and check that callers lose
any stale certification. Test a request large enough to force arena growth.
Compare the static path with allocation counts on both small and large inputs.
A zero count on the small input can hide the offending path. Even perfect
allocation tracking would leave scheduling and deadline risk open.

## Which evidence should survive a rebuild?

* [Go fuzzing](https://go.dev/doc/security/fuzz/) runs seed cases in ordinary
  tests and keeps additional coverage discoveries in a cache. Adopt that
  split for pairs of source revisions that make incremental answers diverge
  from fresh ones. Save both revisions and the query sequence so a second
  agent can replay a failure with an empty cache. [Go lists BSD-3-Clause](https://github.com/golang/go).
* Jonathan Blow's [prototype demo, 2014-10-31](https://www.youtube.com/watch?v=UTqZNujQOlA)
  concerns compile-time execution. Only the listing and description were
  accessible here. [Ivo Balbaert's community account of Jai](https://github.com/Ivo-Balbaert/The_Way_to_Jai/blob/main/book/30B_Manipulating_the_build_process.md)
  describes intercepting compiler messages during a build. Current semantics
  and compiler license remain unverified. For RustyTitan, first expose a read-only
  event stream. If generators follow, record their inputs and limit their
  execution so speculative checks remain replayable.
* [Mojo's numeric types](https://mojolang.org/docs/manual/types/) parameterize
  SIMD by element type and lane count, including one lane for scalar values.
  Try one gain kernel at widths one and four. Compare every output, including
  a short final block, then inspect generated instructions before crediting
  NEON. Preserve target features, width and floating-point policy with each
  result. [Modular](https://github.com/modular/modular#license) lists Mojo
  under Apache-2.0 with LLVM exceptions and separate terms for portions of MAX.
