# A seat at the table · protocol v1

All commands take UTF-8 arguments. Stdout carries JSON, one object per line.
A one-shot command exits 0 on success and 1 on error. A valid comparison
with a witness exits 0. Standard stream failures can terminate the process.

| Command after titan | Successful result |
| --- | --- |
| check FILE | definitions and steps |
| run FILE | main values in step order |
| inspect FILE | map from name to binding, type and values |
| compare BASE CANDIDATE | trial report |
| serve BASE | one response per input frame until EOF |

Every reply includes v (1), id (unsigned request number or null), base
(lowercase SHA-256 of exact base file bytes, or null before a valid base),
ok and either result or error. A source digest tracks text. Preserve CRLF
when computing it. The service loads the base once, emits no greeting on
success and ignores later disk changes. An invalid base emits one error and
exits. Start a new process to replace the base.

## Ask a question

```sh
printf '%s\n' '{"id":1,"op":"run"}' '{"id":2,"op":"why","name":"main","step":3}' |
  ./target/release/titan serve examples/moon.ti
```

Use UTF-8 JSON Lines over stdin, serially, at most 400 KiB per frame
including newline. Drain replies as you go. The final newline may be omitted
at EOF. There is no socket, authentication, JSON-RPC negotiation or write op.
Check v on receipt. IDs are u64. JSON numbers include full i64 values.
Use a lossless integer decoder when an ordinary floating-point parser could
round them. Match booleans separately from integers even in Python.

| op | Additional fields | Scope |
| --- | --- | --- |
| run | none | Base main table |
| inspect | none | Entire base |
| why | name, step | Base inputs and intermediate results at one step |
| try | base, source | Full UTF-8 source string checked against that base digest |

For try, echo the digest from run. See [audition.py](../examples/audition.py)
for the complete exchange. Each candidate starts from the same base. No trial
becomes the subject of a later why. To inspect a candidate independently,
compile it through the library or open it as a separate base.

An inspect binding contains span, deps and expr. Deps are sorted unique user
names. The built-in step appears directly in expressions. An expr has left
and binary. Atoms use JSON strings for references and numbers or booleans
for literals. Binary is null or a pair of operator and right operand.
Operator strings are add, sub, mul, rem, eq and lt. A why result has step
and rows in dependency order, each with name, expr and value. Shared inputs
appear once. This is an evaluation trace, with no causal minimality guarantee.

## Read a trial

| Field | Interpretation |
| --- | --- |
| candidate | Digest of the proposed text |
| edited | Added, removed or structurally changed expressions |
| affected | Edited and downstream names in the old and new graphs |
| evaluated | Candidate tables actually computed |
| reused | Count of other candidate tables copied from the base |
| changed | Names added, removed or with different typed tables |
| witness | null if all main values agree, otherwise step, before and after |

Sets use sorted arrays. A rename is removal plus addition. Reformatting can
change the digest and spans while leaving edited empty. A removed definition
can be changed and absent from evaluated. For acceptance check ok, scope,
side conditions on editable names and witness separately.

## Recover

Compiler errors contain code, message, span and step. For example, compiling
`main = 1 % step` reports this error object.

```json
{"code":"zero","message":"main: remainder by zero","span":{"start":0,"end":15},"step":0}
```

A span covers the trimmed binding, excluding comments. It can be null.
Slice the relevant **bytes** before decoding. On trial failure use the
candidate text. Arithmetic supplies the failing step. Other diagnostics
use null. Match code rather than message.

- size, syntax, name, atom, integer, operator, duplicate, entry, unknown,
  cycle, type, zero and overflow describe source problems. Unknown can
  also mean a missing why root. Step outside the domain gives code step.
- usage and io concern CLI arguments or files. Request and frame errors
  use codes request and frame with null id. Invalid JSON, bad field types,
  unknown operations and extra fields are rejected. A mismatched digest gives
  stale. These errors carry code and message. The next input line remains usable.
- No cancellation, partial typing, transaction commit or untrusted multi-tenant
  isolation. Keep input local. The byte caps do not impose an elapsed time limit.
