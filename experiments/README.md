# Fireflies · 2026-12-28

How much feedback fits between two beats? **Background scouting only.**
[Raw samples](2026-12-28-background.json) from clean commit `fdce760`.
One short session, a toy workload and no statistical independence assumed.
No model, server other than the test child, terminal rendering in the timed
region, audio processing or generated guest machine code.

## What ran

From the repository root, using the release profile and a populated Cargo cache:

```sh
cargo build --release --locked --offline --bins --examples -j 2
timeout 45 python3 experiments/fireflies.py > target/fireflies.json
python3 experiments/summarize.py target/fireflies.json
python3 experiments/summarize.py experiments/2026-12-28-background.json
```

For exact historical code use the recorded revision in a separate checkout.
After the run we corrected the logger's kernel field. Python's
`platform.release()` returned the Android version 17 here.
`os.uname().release` and `uname -r` gave
`6.6.127-android15-8-p51d15ae-abogkiS938USQSEDZL3-4k`.
The original JSON is unchanged.

## Device log

- Termux app-private working directory. SM-S938U, SM8750, aarch64,
  Android 17. Rust and Cargo 1.100.1, rustfmt 1.11.0, Clippy 0.1.100,
  rustc host aarch64-linux-android with LLVM 21.1.8 and target feature neon.
  Clang and LLD 21.1.8, Git 2.98.0, Python 3.14.11.
  No perf, simpleperf or rust-analyzer found on PATH. No install needed.
- Initial probe with `getprop ro.product.model`, `getprop ro.soc.model`,
  `rustc -vV`, `rustc --print cfg`, `df -h .` and /proc. About 16 GiB
  free disk at 93% usage. MemTotal 11,379,712 kB, MemAvailable 4,212,416 kB
  initially, 3,889,276 kB at run start. Memory PSI denied.
- Initial cpuset top-app allowed 0–7. Under /sys/devices/system/cpu,
  cpufreq policies 0–5 and 6–7 reported maxima 3,532,800 and 4,473,600 kHz.
  cpu0 and cpu6 cache index2 shared lists matched these groups. Sizes absent.
  These are topology observations. We did not measure clocks, bandwidth or cache misses.
- All 24 server and 99 Rust harness placement samples showed cpuset moderate,
  CPU cgroup background and allowed list 0–1,4–5. Last observed processors
  covered those four. We sampled between server pairs and approximately every
  10 ms for the Rust child. The supervisor can perturb scheduling. Short-lived
  launch children were not individually traced. No pinning or priority changes.
- Raw thermal_zone0 (aoss-0) went from 42400 to 42800. Sensor meaning
  insufficient to infer CPU temperature or throttling. Battery temperature
  sysfs read denied. Power, energy, ambient conditions and UI state unknown.
  No claim of a sustained or foreground rate.

## Process and transport

24 measurements per row. Times in microseconds, nearest-rank p95.
Python perf_counter_ns around a subprocess or a flushed write through readline.
Validation and JSON decoding follow timing. Pipes include Python and OS overhead.
The protocol uses the five-definition moon fixture. Each edit sends waltz in full.

| Boundary | Median | p95 |
| --- | ---: | ---: |
| New process, run file, exit | 6501.354 | 8935.938 |
| Resident run, already computed table | 28.021 | 112.656 |
| Resident try, parse and compare | 51.041 | 98.386 |

The first new process took 6898.386 µs. The single serve launch through
first run took 6626.094 µs. File caches were uncontrolled. These launches
reset compiler state only. The hash pass itself reads binaries before timing.
No storage-cold claim. Subsequent run and try alternate order across pairs.
Requests/replies in bytes including newline were 20/202 and 234/401 as
recorded by the harness. Byte counts do not predict token counts.

Resident server VmRSS and VmHWM both read 3472 kB at every sample.
Largest Rust harness VmHWM sample 3916 kB. These Linux process counters include
shared pages and omit the Python driver. They cannot isolate heap use per edit.

## In-process experiment

Rust Instant times 24 pairs of batches per fixture, alternating order after
one untimed call per path. Each batch repeats the same comparison 16 times.
Report median and p95 of **batch averages** in µs per comparison. Include parsing,
scheduling, checked evaluation or table copying, source digest, diff and result
drop. Exclude building the immutable base, JSON and pipes. The Rust control
runs the same comparison with candidate table reuse disabled. Both paths
share code, so a bug in both can escape. A separate hand-written modulo
oracle checks the example in tests.

| Edit | Reused | Cached median | Fresh median | Cached p95 | Fresh p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Equivalent period | 4/5 | 12.935 | 14.868 | 13.470 | 15.130 |
| Different period | 1/5 | 15.719 | 15.853 | 17.669 | 15.889 |
| Chain tail | 127/128 | 436.377 | 578.481 | 598.538 | 784.600 |
| Chain root | 0/128 | 824.507 | 810.522 | 998.031 | 951.673 |

Tail and root both increase every main observation by one. Moving the edit
upstream changes how much work is reusable. The cached path won 22 of 24
tail pairs and 10 of 24 root pairs. Full invalidation still pays for comparisons.
The small difference on waltz is especially weak evidence given its tail.
These observations justify a wider test. They do not predict scaling to Rust,
general agent loops, native kernels or a full IDE.

Next vary fan-out, whitespace edits, invalid requests and edit locality.
Record individual latencies for tails, randomize fixture order across runs,
separate parse and schedule costs, and compare repeated foreground sessions
only under agreed conditions. For runtime comparisons first introduce a
lowered kernel and an equivalent Rust loop with identical overflow policy.
