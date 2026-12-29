# A language that fits in one bar

Experimental semantics, revision 1. The small domain lets us inspect every
input. Music supplies convenient examples. A scheduler or a four-bit truth
table works just as well.

## Grammar

```text
file       := line (LF line)*
line       := [binding] [comment]
binding    := name "=" atom [op atom]
atom       := name | "step" | "true" | "false" | integer
op         := "+" | "-" | "*" | "%" | "==" | "<"
integer    := "-"? [0-9]+
name       := [A-Za-z_] [A-Za-z_0-9]{0,63}
comment    := "#" <through end of line>
```

Use UTF-8, LF or CRLF and at least one ASCII whitespace character between
tokens. Indentation, trailing whitespace, comments and blank lines are free.
Names are case sensitive. Reserve step, true and false. Define main exactly
once. Pick any order. Forward references work. Cycles, missing names and
duplicate declarations fail. Maximum 512 definitions and 65,536 bytes including
comments. Each extra operation needs its own name. There is no precedence puzzle.

## Contract

- Step is the sole external input, an i64 in 0 through 15. All definitions
  are pure. No state crosses steps. The observable result is main's typed table.
- Literals are signed decimal i64 or bool. Leading zeroes are decimal.
  Arithmetic and less-than require two integers. Less-than returns bool.
  Equality requires matching types and returns bool. There are no conversions.
- Addition, subtraction, multiplication and remainder use checked Rust i64
  rules in every profile. Remainder follows the dividend's sign.
  Zero divisor and minimum integer remainder by −1 fail. The latter overflows.
- Evaluation and type validation are fused. Every allowed operator fixes its
  result type from its operands. There are no branches, so by induction from
  literals and step, successful tables have one type. All bindings must succeed
  for all steps, including disconnected ones. There is no separate runtime trap.
- First parse error wins in file order. Then check the entry, then references
  and cycles, then evaluate in dependency order with lexical tie breaking.
  Arithmetic reports the earliest failing step **within the chosen binding**.

Try `d = 6 - step` followed by `main = 1 % d` on the next line.
At step 6 the denominator is zero. A diagnostic identifies the second
binding. Multiplying its result by zero elsewhere cannot make the build valid.

## Glossary

| Word | Meaning here |
| --- | --- |
| Binding | One named expression and its source span |
| Span | Zero-based half-open byte range, including internal whitespace |
| Table | Sixteen tagged integer or boolean observations |
| Snapshot | Successfully checked file, graph, order, tables and text revision |
| Trial | Full replacement checked relative to a fixed base, then discarded |
| Witness | First step with different typed main values |
| Impact | Possible downstream reach of structural edits |
| Reuse | Copying an old table after validating its expression and inputs |

## Design questions

- Infix nesting saves names. Named intermediates give stable inspection handles.
  Compare how often repair agents hit the wrong binding in both syntaxes.
- Total checking is excellent for a finite graph. An expanding domain will need
  a distinction between static rejection, dynamic failure and unproved safety.
  Try inferred ranges and optional preconditions before adding a solver.
- For buffers, start with immutable slices and one exclusive output borrow.
  Consider moves for owned state and explicit parameter lifetimes at foreign
  calls. Compare diagnostics and generated copies to Rust. No pointers today.
- Explore generics over sample type and block size with bounded specialization.
  Track compile-time cost and binary size alongside vectorization.
  Compile-time expressions should be pure, fuel-limited and replayable.
- State, floating point, NaNs, signed zero and time complicate agreement.
  Decide on exact bits, tolerances or perceptual review per observation before
  accepting a rewrite. Keep integer semantics as a regression oracle.
