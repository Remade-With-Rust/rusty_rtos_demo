# rusty_rtos_demo — the ledger

Every number this package claims, with the run that produced it. A row
without a method is not a number. Counters before clocks; an external oracle
before a self-metric; the method line names the machine, the pinning, the arm
order and the null-arm floor for anything timed.

This package's numbers are conformance counts, and instruction counts of the
corpus itself under QEMU. It has no timing.

## What a corpus run costs, in instructions (2026-12-26)

Every trace is byte-identical before and after: 88 of 88 work anchors
unmoved by the fourteen `perf` commits since `f22885b`, the commit that brought
the bench, and `tests/conformance.rs` still meets all 25 pins of the C kernel's own traces.

| rows | what it runs | before | after | change |
|---|---|---|---|---|
| `c_` | one core, trace formatted and digested | 338,861,788 | 276,264,130 | −18.5 % |
| `q_` | one core, the bytes only counted | 238,366,945 | 193,144,548 | −19.0 % |
| `o_` | one core, driven by `step_once` | 34,462,635 | 28,382,898 | −17.6 % |
| `s_` | two cores | 227,565,729 | 182,363,763 | −19.9 % |

83 rows are down, by 9.1 % to 70.9 %. Two are up: `digest_short`, 512,036 →
786,041 (+53.5 %), the price of the digest's wide loop on writes of a few
bytes and already inside the `c_` rows; and `names`, 297,159 → 376,559, which
walks `Scenario::all()` and has 26 names to look up now instead of 21.

| vein | commit | what | row | before | after |
|---|---|---|---|---|---|
| trace formatting | `2a65b11` | a number that fits 32 bits is divided at 32 | `c_dynamic` | 20,881,583 | 19,736,857 (−5.5 %) |
| | `8833f5b` | the exits column is written like every other number | `fmt_exits` | 14,869,272 | 10,272,980 (−30.9 %) |
| | `2d3a451` | a number below ten thousand needs no scratch | `q_dynamic` | 12,778,566 | 12,030,675 (−5.9 %) |
| digest | `7b084dc` | four bytes a pass | `c_dynamic` | 19,736,857 | 18,680,001 (−5.4 %) |
| scenario steps | `cfe6a20` | semtest's counting loop keeps its count in a register | `c_semtest` | 37,252,087 | 26,733,874 (−28.2 %) |
| | `d2f83c0` | the echo tasks send and receive in place | `q_MessageBufferDemo` | 15,870,574 | 15,527,134 (−2.2 %) |
| | `22c3b8d` | the non-blocking reader keeps no copy of what it read | `q_StreamBufferDemo` | 15,730,556 | 15,344,496 (−2.5 %) |
| runner loop | `d881761` | a body's tag is a byte of its own | `q_QueueOverwrite` | 13,923,348 | 13,786,983 (−1.0 %) |
| | `e251851` | a body's answer is one byte | `q_countsem` | 9,552,414 | 9,289,059 (−2.8 %) |
| tick interrupt halves | `8ccff9b` | a half with nothing to do says so | `q_MessageBufferAMP` | 3,210,217 | 1,025,136 (−68.1 %) |
| | `cfdf2a3` | IntQueue's half runs in place | `q_IntQueue` | 20,930,957 | 19,555,583 (−6.6 %) |
| | `3bf4884` | two more stop taking a copy they never read | `s_QueueOverwrite` | 7,250,579 | 7,030,360 (−3.0 %) |
| two-core runner | `57a699f` | one pair of borrows for a run | `s_PollQ` | 6,437,248 | 6,189,690 (−3.8 %) |
| | `9ad1021` | a step's bookkeeping asks only what can have changed | `s_dynamic` | 6,274,309 | 6,229,563 (−0.7 %) |

Each commit body lists every row it moved, in both directions.

**These percentages are for the pinned lengths.** No row passes 10,000 ticks, and
`2d3a451` makes a number of five digits or more dearer. An independent review
added long runs: PollQ at 200,000 ticks 171,004,640 -> 188,237,097 (+10.1 %) and
dynamic at 40,000 ticks 387,432,394 -> 401,630,116 (+3.7 %) for that commit alone.
Over the whole branch both are still down: 215,200,079 -> 187,038,427 (-13.1 %)
and 448,428,597 -> 399,705,964 (-10.9 %).

Tried and refused, with the number that refused it:

| idea | what it cost |
|---|---|
| digest with `chunks_exact(2)` in a closure | `digest_long` −15.3 %, the corpus +14 to +20 % |
| digest at 8/4/2/1, 8/4/loop, 4/2/1 or 4 + `match` | `c_` +26.6, +28.4, +4.7 and +9.2 %; `s_` +30.6, +32.5, +5.4 and +11.8 % |
| the first three of those, `inline(always)` | `c_` −0.20, +0.01, +0.50 %; `s_` +0.83, +0.88, +1.33 % |
| semtest's loop behind `black_box` | `c_semtest` 45,515,682 where the base was 37,252,087 |
| semtest's loop left in line in the runner's | `c_semtest` 26,682,159, and every other `q_` row up 0.2 to 0.8 % |
| testing for `Continue` before asking whether a body spawned | `o_StreamBufferDemo` lost more than `q_` gained |
| the tick halves' `match` reordered and nothing else | `q_death` +1.6 %, 66 rows up |
| every tick half through `&mut self` | `q_IntQueue` −3.3 %, `q_StreamBufferInterrupt` +26.9 % |
| QueueSet and ApiSweep halves handing back the whole hook | `q_ApiSweep` +15.9 %, `q_QueueSet` +3.8 % |
| the two-core bookkeeping changes one at a time | `s_` +0.02 % with 11 rows up; −0.17 % with 6 up; together, none up |

Left for another package: UTF-8 validation of object names is about 9 % of a
`c_` row and is called from `rusty_rtos_core`; the kernel copies its tick hook
out and back on every tick a hook wants. The digest has one win, not two.

Method: `bench/rv32-ir`, rv32imac, `-O2`, no LTO, one codegen unit in both
arms, QEMU `virt` with `-icount`, `minstret` read either side of the row. The
count is exact: there is no spread to quote and no time in it, and it says
nothing about cache or flash wait states. The kernel and the other siblings
were the same checkout in both arms.

## The corpus against the C kernel (2026-09-09, K1)

| scenario | lines identical at 100,000 ticks | ticks | yields | exits |
|---|---|---|---|---|
| `dynamic` | 1,219,231 | 100000 | 179588 | 1066689 |
| `PollQ` | 117,417 | 100051 | 2056 | 105608 |
| `BlockQ` | 1,344,460 | 100011 | 195466 | 1282272 |
| `semtest` | 1,503,634 | 100000 | 64837 | 1163649 |
| `countsem` | 966,326 | 100000 | 21001 | 1280002 |
| `recmutex` | 1,385,862 | 100000 | 40923 | 1068657 |
| `blocktim` | 131,384 | 100062 | 4505 | 114313 |
| `QPeek` | 486,871 | 100000 | 88964 | 414030 |
| `GenQTest` | 1,253,579 | 100000 | 150435 | 1299809 |
| **all nine** | **8,408,764** | equal on both sides | equal | equal |

| gate | result | method |
|---|---|---|
| scenarios covered | **9 of 9** | the K1 corpus complete: 34 demo tasks as resumable state machines |
| the gate | `kairos conform --all --ticks 100000` from the umbrella | the C arm is FreeRTOS-Kernel V11.3.1 @ `3a22924e` on its Posix port under the sim-contract-v1 patch, built by `kairos oracle build` |
| counters | ticks, yields, exits and line counts equal on both sides, every scenario | the `KAIROS_RESULT` line both harnesses print |
| each scenario's own check | pass, all nine | every `xAre...StillRunning()` remade with the C's own counters and error latches, so a scenario that traced correctly but did the wrong work still fails |
| the same nine at 2000 ticks | identical, and pinned | `tests/conformance.rs` asserts the counters, the line count, the byte count and an FNV-1a/64 digest **of the C kernel's own trace file** for all nine. It needs no C toolchain and so runs in CI. Poisoning one pinned number fails the test, so the gate is not vacuous |
| determinism | two runs of the sim agree on exits, lines and the trace digest, all nine | `tests/conformance.rs::every_scenario_is_deterministic` |

## The corpus against the C kernel (2026-09-09, K2)

Six scenarios more, and with them the first *interrupt* halves, the
software timer daemon and event groups.

| scenario | lines identical at 100,000 ticks | ticks | yields | exits |
|---|---|---|---|---|
| `QueueOverwrite` | 1,300,381 | 100000 | 1001 | 1600001 |
| `QueueSetPolling` | 1,373,605 | 100000 | 34334 | 1066673 |
| `IntSemTest` | 132,892 | 100001 | 5114 | 119569 |
| `StreamBufferInterrupt` | 113,299 | 100009 | 1331 | 104709 |
| `TimerDemo` | 156,491 | 100000 | 7128 | 133355 |
| `EventGroupsDemo` | 1,202,786 | 100003 | 248478 | 825505 |
| `MessageBufferAMP` | 120,513 | 100032 | 3469 | 103217 |
| **all sixteen** | **12,808,722** | equal on both sides | equal | equal |

| gate | result | method |
|---|---|---|
| scenarios covered | **16**, of which 14 are on K2's list of eighteen | the other two are K1's; `IntQueue` is out of scope for a signal-driven host port, and the four that remain are blocked above the kernel (umbrella `docs/LEDGER.md`) |
| the gate | `kairos conform --all --ticks 100000` from the umbrella | as K1's |
| offline regression | all sixteen pinned by counters, line count, byte count and an FNV-1a/64 digest of the C kernel's own 2000-tick trace file | `tests/conformance.rs::every_scenario_reproduces_the_c_kernels_trace_and_counters` |
| Miri | green over all sixteen | `cargo +nightly miri test --workspace`, 891.8 s: every scenario twice at 20 ticks (`cfg!(miri)` shortens them so the interpreter can finish), which is what puts the arenas, the lists, the byte allocator and the timer ring through an interpreter that checks them |

## The build fact (2026-09-09)

| gate | result | method |
|---|---|---|
| `cargo test --workspace` | 2 tests pass, covering all nine scenarios | the two above |
| `cargo check -p rusty_rtos_demo-core --no-default-features` and `--features alloc` on `thumbv7em-none-eabihf`, `thumbv8m.main-none-eabihf`, `riscv32imac-unknown-none-elf`, `riscv32imafc-unknown-none-elf` | all 8 rungs pass | `kairos check rusty_rtos_demo --fmt --clippy --test --deny`, exit 0. The corpus is allocator-free by construction, which is what lets K3 run it on a chip |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean | same run |
| `cargo deny check` | advisories ok, bans ok, licenses ok, sources ok | same run |
| Miri | green over the whole kernel through this corpus | `cargo +nightly miri test --workspace`, 779 s, miri 0.1.0 of 2026-09-08 — all nine scenarios, twice each, at 20 ticks (`cfg!(miri)` shortens them so the interpreter can finish), which exercises the scheduler, the lists, the arenas, the queues, the semaphores and the mutexes |
