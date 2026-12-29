# Can a compiler talk an agent out of a bad idea?

Research notebook • 2026-12-28 • All links consulted that day. Dates beside papers
identify the work. Manuals are living sources. These are literature findings and
design proposals. No paper results were reproduced and no agent experiment has run.

## Give the proposer a good critic

- **During synthesis.** Solar-Lezama and colleagues iteratively fill holes and search
  for counterexamples against a separate specification in
  [Combinatorial Sketching for Finite Programs (2006)](https://people.csail.mit.edu/asolar/papers/Solar-LezamaTBSS06.pdf).
  The finite search space matters. A model can suggest a candidate without supplying
  any completeness guarantee. Titan could retain each verified counterexample as a regression.
- **While generating a prefix.** Mündler et al. use type inference and a search for
  inhabitable types to prune possible model continuations. They report fewer
  compilation errors on code tasks in [Type-Constrained Code Generation (2025)](https://arxiv.org/abs/2504.09246).
  For a model-independent first experiment, return the expected type and in-scope
  compatible names at an edit site. This gives up token-level enforcement and works
  with a plain text client. A compatible name can still denote the wrong value.
- **After a failed check.** Yasunaga and Liang's [DrRepair (2020)](https://proceedings.mlr.press/v119/yasunaga20a.html)
  connects symbols in diagnostics to their occurrences in source. Their trained
  system improved repairs on DeepFix and SPoC. Whether a short dependency path
  alone helps a general agent remains open. Test it separately from JSON formatting.
- **After a green test run.** Qi et al. found errors in patch evaluation and patches
  that passed tests yet failed to fix the underlying bug in
  [their ISSTA study (2015)](https://people.csail.mit.edu/rinard/paper/issta15.pdf).
  Exercise the grader with deliberately wrong patches. Reject attempts to delete
  the observation being graded.
- **At optimization time.** Cummins et al. train on compiler representations for
  tasks including size optimization and disassembly in
  [Meta LLM Compiler (2024)](https://arxiv.org/abs/2407.02524).
  An agent could suggest a rewrite using typed terms. Check each resulting pair
  before timing it. Smaller code alone says little about audio callback deadlines.

## Which claim did the checker actually establish?

| Precedent | Consequence for a future Titan evidence record |
| --- | --- |
| [Liquid Types, Rondon, Kawaguchi and Jhala (2008)](https://goto.ucsd.edu/~rjhala/papers/liquid_types.html) infers refinements using candidate predicates. | Start with range facts. Record assumptions, including the numeric model. A mathematical integer lemma can miss checked machine overflow. |
| [Dafny verification guide](https://dafny.org/dafny/VerificationOptimization/VerificationOptimization) documents contract checking and solver variability. | Give obligations separate identities. Keep timeouts as unknown. Include solver version, budget and assumptions. |
| [Lean kernel](https://lean-lang.org/doc/reference/latest/Elaboration-and-Compilation/) checks proof terms. [Axiom inspection](https://lean-lang.org/doc/reference/latest/Axioms) exposes trust dependencies. | Record which definitions and axioms an accepted claim depends on. An admitted goal deserves a visible flag. |
| [Proof-Carrying Code, Necula (1997)](https://personal.utdallas.edu/~hamlen/Papers/necula97proofcarrying.pdf) separates the proof producer from the host checking its own policy. | Bind a future certificate to an exact artifact, policy and checker. Consumers should be able to recheck it independently. |
| [Alive2, Lopes et al. (2021)](https://pldi21.sigplan.org/details/pldi-2021-papers/5/Alive2-Bounded-Translation-Validation-for-LLVM) validates particular LLVM translations with limits such as loop unrolling bounds. | Expose the bounds. Define observables at Titan level before lowering. A valid backend rewrite cannot rescue an incorrect frontend translation. |

**A mischievous test case.** Under strict checked signed arithmetic, replacing
`0 * (x + 1)` with `0` loses an overflow at the largest representable `x`.
Here `x` denotes an intermediate value, which can approach a type limit even
when the step input is small. A grader comparing successful results alone
can happily approve the bug.
Compare values *and* failures. Record a witness with both outcomes and the
exact source revisions. Keep measured latency separate from semantic claims.

## Proposed experiment · The Alibi

Can a dependency path improve correct repairs within three attempts?

1. Freeze 30 small sources and intent statements, ten each for type errors,
   wrong-but-well-typed references and changes that disturb a second consumer.
   Include tempting same-type decoys. Before running agents, test the grader
   on known repairs, constant answers and accidental edits outside the target.
2. Give the same model each task in fresh contexts under three conditions.
   Use plain diagnostics, the same facts in structured form, then structured
   facts plus one dependency path to the affected observation. Hold source,
   visible checks, tool budget and sampling settings fixed. Shuffle condition
   order, record seeds where supported and retain malformed responses.
3. Restrict edits to one named expression. Grade the last submitted candidate
   by fresh analysis and held-out fixtures that vary literals upstream and
   check all required outputs at all 16 steps against an independent oracle.
   Exhausting the steps of one program still leaves the other fixtures unseen.
   Score missing submissions and timeouts as failed tasks, retaining distinct causes.
4. Primary comparison is paired hidden-suite passes with and without the path
   in the structured conditions. A tie or loss fails the pilot prediction.
   Report paired wins and losses, check-only passes, actual tokenizer counts
   where available, bytes, tool calls and elapsed time separately. Archive
   prompts, transcripts and grader revision locally. A small pilot can guide
   a replication, with no claim of generality across models or workloads.

## Reuse boundaries

The [Dafny repository](https://github.com/dafny-lang/dafny/blob/master/LICENSE.txt)
uses MIT and [Lean 4](https://github.com/leanprover/lean4/blob/master/LICENSE)
uses Apache-2.0. Meta lists a custom license and acceptable use terms in the
[model card](https://huggingface.co/facebook/llm-compiler-7b/blob/main/README.md).
These notes import no third-party code, weights, papers or datasets. Check each
artifact's own terms at the chosen revision before reuse. Other implementation
and dataset licenses were outside this literature pass.
