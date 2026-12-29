# ADR 1 · A finite stage for a compiler

Accepted for the first experiment, 2026-12-28. Revisit when we add state or parameters.

Can an agent ask which edits matter, receive a concrete witness and walk away
without cleaning up a build directory? Restrict the first programs to pure
definitions over one step in 0 through 15. For every successful build we can
afford to compute the entire observable function. A downstream query may reuse
a prior answer when its expression and every direct input's typed table are
unchanged. That gives us both an optimization and a way to try to disprove it.

| Choice | Decision | Cost |
|---|---|---|
| Standalone text and Rust library | Start here. Names double as query handles. One expression per binding keeps graph edges visible. | Tiny language, weak editing recovery |
| Rust extension or macro | Defer. Useful for host integration, awkward for our own invalid programs and diagnostics. | Lose Cargo integration for guest programs |
| IR only | Use a small internal graph. Keep text authoritative for diffs and comments. | Reparse every request |
| Compiler service | Thin local stdio adapter. One immutable base per process, discard every trial. | No collaborative persistence, merge or remote access |
| Native first | Defer until an interpreter can serve as an oracle for a meaningful kernel. | Cannot evaluate generated code speed yet |

Independent Codex review raised two distinct traps. A change of value can hide
behind a stable type, and reachability alone tells us nothing about actual work
saved. Record edits, possible impact, recomputation and observed changes
separately. Compare every optimized path to a fresh one. A small witness is
easier to audit than a large explanation, but only under an explicit observation
contract. See the [source notes](prior-art.md) for the influences.
