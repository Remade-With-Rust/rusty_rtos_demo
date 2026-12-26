//! Exact rv32 rows for the conformance corpus and the parts it is made of.
//!
//! * `c_*`: a pinned scenario at its own tick floor, digested, as the firmware
//!   cells run it. The anchor folds the digest, bytes, ticks, yields, exits,
//!   lines, steps and the verdict; `PINS` in the summary row counts the
//!   scenarios that match the C kernel's own numbers.
//! * `q_*`: the same run into a sink that only counts bytes, so the runner and
//!   the bodies are not buried under the hash.
//! * `o_*`: driven by `step_once`, as a conformance session does.
//! * `fmt_*`, `digest_*`, `pins_*`: the trace printer, the sink and the table
//!   alone. `common` is the corpus's own mix; `wide` is long names, big ticks
//!   and edge values.
//! * `s_*` (SMP=1): the two-core corpus.
#![no_std]
#![no_main]
use panic_halt as _;
use riscv as _;
mod rig;
use core::cell::RefCell;
use core::fmt;
use core::hint::black_box;
use rig::{fold, pass, row};
#[cfg(not(feature = "smp"))]
use riscv_semihosting::hprintln;
use rusty_rtos_demo_core::pins::{pins, Digest, Pin};
use rusty_rtos_demo_core::runner::{Runner, Shared, Verdict};
use rusty_rtos_demo_core::step_limit_for;

const TINY: bool = cfg!(feature = "tiny");
const BASIS: u64 = 0xcbf2_9ce4_8422_2325;

/// A sink that costs next to nothing and still sees every write.
#[derive(Default)]
#[cfg_attr(feature = "smp", allow(dead_code))]
struct Count(u32, u32);
impl fmt::Write for Count {
    #[inline]
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.0 = self.0.wrapping_add(s.len() as u32);
        self.1 = self
            .1
            .wrapping_add(u32::from(s.as_bytes().last().copied().unwrap_or(0)));
        Ok(())
    }
}

fn verdict_anchor(v: &Verdict, a: u64, b: u64) -> u64 {
    let mut h = BASIS;
    for x in [
        a,
        b,
        v.ticks,
        v.yields,
        v.exits,
        v.lines,
        v.steps,
        u64::from(v.pass),
        u64::from(v.runaway),
    ] {
        h = fold(h, x);
    }
    h
}

fn ticks_of(run_ticks: u64) -> u64 {
    if TINY {
        200
    } else {
        run_ticks
    }
}

fn digested(pin: &Pin<Digest>) -> (Verdict, u64, usize, u64) {
    let kernel = Runner::kernel_for(Digest::new()).ok().unwrap();
    let shared = RefCell::new(Shared::default());
    let t = ticks_of(black_box(pin.run_ticks));
    let v = {
        let mut r = Runner::new(&kernel, &shared);
        (pin.start)(&mut r, t).ok().unwrap();
        r.run(step_limit_for(t))
    };
    let asserted = shared
        .borrow()
        .assert
        .map_or(0, |(_, line)| u64::from(line));
    let d = Runner::into_writer(kernel);
    (v, d.hash(), d.bytes(), asserted)
}

#[cfg(feature = "smp")]
fn all_rows() {
    for pin in &pins::<Digest>() {
        // `death` is undefined on two cores: tests/smp_conformance.rs says why.
        if pin.name == "death" {
            continue;
        }
        let mut name = heapless_name("s_", pin.name);
        row(name.as_str(), || {
            let (v, h, b, asserted) = digested(pin);
            fold(verdict_anchor(&v, h, b as u64), asserted)
        });
    }
}

/// `prefix` + `name` without an allocator.
struct Name([u8; 40], usize);
impl Name {
    fn as_str(&mut self) -> &str {
        core::str::from_utf8(&self.0[..self.1]).unwrap()
    }
}
fn heapless_name(prefix: &str, name: &str) -> Name {
    let mut n = Name([0; 40], 0);
    for b in prefix.bytes().chain(name.bytes()) {
        n.0[n.1] = b;
        n.1 += 1;
    }
    n
}

#[cfg(not(feature = "smp"))]
mod one {
    use super::*;
    use core::fmt::Write as _;
    use core::pin::pin;
    use rusty_rtos_core::handle::{
        EventGroupHandle, QueueHandle, StreamBufferHandle, TaskHandle, TimerHandle,
    };
    use rusty_rtos_core::priority::Priority;
    use rusty_rtos_core::trace::{Event, Trace};
    use rusty_rtos_demo_core::runner::Step;
    use rusty_rtos_demo_core::trace::LineTrace;
    use rusty_rtos_demo_core::{pollq_async, Scenario};

    fn asynced<W: fmt::Write>(sink: W) -> (Verdict, W) {
        let kernel = Runner::kernel_for(sink).ok().unwrap();
        let shared = RefCell::new(Shared::default());
        let t = ticks_of(black_box(2000));
        let v = {
            let (p, c) = pollq_async::tasks(&kernel, &shared).ok().unwrap();
            let (mut p, mut c) = (pin!(p), pin!(c));
            let mut r = Runner::new(&kernel, &shared);
            pollq_async::start(&mut r, t, p.as_mut(), c.as_mut())
                .ok()
                .unwrap();
            r.run(step_limit_for(t) * 4)
        };
        (v, Runner::into_writer(kernel))
    }

    fn counted(pin: &Pin<Count>, by_hand: bool) -> u64 {
        let kernel = Runner::kernel_for(Count::default()).ok().unwrap();
        let shared = RefCell::new(Shared::default());
        let t = ticks_of(black_box(pin.run_ticks));
        let v = {
            let mut r = Runner::new(&kernel, &shared);
            (pin.start)(&mut r, t).ok().unwrap();
            if by_hand {
                let (mut steps, mut ok) = (0u64, false);
                while steps < step_limit_for(t) {
                    steps += 1;
                    if let Step::Finish(p) = r.step_once() {
                        ok = p;
                        break;
                    }
                }
                r.verdict(steps, ok, false)
            } else {
                r.run(step_limit_for(t))
            }
        };
        let c = Runner::into_writer(kernel);
        verdict_anchor(&v, u64::from(c.0), u64::from(c.1))
    }

    /// The corpus's own mix: short names, small ordinals, four-digit ticks.
    fn common(t: &mut LineTrace<Digest>, n: u64) {
        let task = TaskHandle::NULL;
        let q = QueueHandle::from_raw(black_box(2));
        t.event(
            0,
            Event::QueueCreate {
                queue: q,
                name: "",
                length: black_box(10),
            },
        );
        for i in 0..n {
            let tick = black_box(900 + i);
            let name = black_box("QConsNB");
            t.event(tick, Event::TaskIncrementTick { tick });
            t.event(tick, Event::QueueSend { queue: q, name: "" });
            t.event(tick, Event::MovedTaskToReadyState { task, name });
            t.event(tick, Event::QueueReceive { queue: q, name: "" });
            t.event(tick, Event::TaskSwitchedOut { task, name });
            t.event(
                tick,
                Event::TaskSwitchedIn {
                    task,
                    name: black_box("IDLE"),
                },
            );
            t.event(tick, Event::BlockingOnQueueReceive { queue: q, name: "" });
            t.event(
                tick,
                Event::TaskDelay {
                    task,
                    name,
                    ticks: black_box(200),
                },
            );
        }
    }

    /// Every other shape, and the edges: a tick past 32 bits, `portMAX_DELAY`
    /// at both widths, a negative timer command, a slot past the table.
    fn wide(t: &mut LineTrace<Digest>, n: u64) {
        let task = TaskHandle::NULL;
        let timer = TimerHandle::NULL;
        let q = QueueHandle::from_raw(black_box(200));
        let g = EventGroupHandle::from_raw(black_box(1));
        let b = StreamBufferHandle::from_raw(black_box(3));
        t.event(0, Event::EventGroupCreate { group: g });
        t.event(
            0,
            Event::StreamBufferCreate {
                buffer: b,
                is_message_buffer: true,
            },
        );
        for i in 0..n {
            let tick = black_box(
                [7, 3_600_000, 0xffff_fff0, 0x1_0000_0000, u64::MAX - 99][(i % 5) as usize]
                    + i % 90,
            );
            let name = black_box("LongTaskNam");
            t.event(
                tick,
                Event::TaskDelayUntil {
                    task,
                    name,
                    wake_at: black_box(u64::MAX),
                },
            );
            t.event(tick, Event::QueueSendFailed { queue: q, name: "" });
            t.event(
                tick,
                Event::EventGroupSetBits {
                    group: g,
                    bits: black_box(0x00ff_ffff),
                },
            );
            t.event(
                tick,
                Event::EventGroupWaitBitsEnd {
                    group: g,
                    bits: black_box(0),
                    timed_out: true,
                },
            );
            t.event(
                tick,
                Event::StreamBufferSend {
                    buffer: b,
                    bytes: black_box(99),
                },
            );
            t.event(
                tick,
                Event::TimerCommandSend {
                    timer,
                    name,
                    command: black_box(-1),
                    value: black_box(100),
                },
            );
            t.event(
                tick,
                Event::TaskPrioritySet {
                    task,
                    name,
                    priority: Priority::new(black_box(5), 7).ok().unwrap(),
                },
            );
            t.event(
                tick,
                Event::TaskNotify {
                    task,
                    name,
                    index: black_box(2),
                },
            );
            t.event(tick, Event::LowPowerIdleBegin);
        }
    }

    fn printed(exits: bool, work: fn(&mut LineTrace<Digest>, u64), n: u64) -> u64 {
        let mut t = LineTrace::new(Digest::new()).with_exit_column(exits);
        t.note_exits(black_box(21_346));
        work(&mut t, n);
        let (lines, failed) = (t.lines(), t.failed());
        let d = t.into_writer();
        fold(
            fold(fold(d.hash(), d.bytes() as u64), lines),
            u64::from(failed),
        )
    }

    pub fn all_rows() {
        let mut pinned = 0u32;
        let mut ran = 0u32;
        for pin in &pins::<Digest>() {
            row(heapless_name("c_", pin.name).as_str(), || {
                let (v, h, b, _) = digested(pin);
                ran += 1;
                pinned += u32::from(
                    v.pass
                        && h == pin.digest
                        && b == pin.bytes
                        && v.ticks == pin.ticks
                        && v.yields == pin.yields
                        && v.exits == pin.exits
                        && v.lines == pin.lines,
                );
                verdict_anchor(&v, h, b as u64)
            });
        }
        row("c_PollQ-async", || {
            let (v, d) = asynced(Digest::new());
            verdict_anchor(&v, d.hash(), d.bytes() as u64)
        });
        row("q_PollQ-async", || {
            let (v, c) = asynced(Count::default());
            verdict_anchor(&v, u64::from(c.0), u64::from(c.1))
        });
        for pin in &pins::<Count>() {
            row(heapless_name("q_", pin.name).as_str(), || {
                counted(pin, false)
            });
            if matches!(pin.name, "PollQ" | "GenQTest" | "StreamBufferDemo") {
                row(heapless_name("o_", pin.name).as_str(), || {
                    counted(pin, true)
                });
            }
        }

        let n = if TINY { 20 } else { 2_000 };
        row("fmt_common", || printed(false, common, n));
        row("fmt_wide", || printed(false, wide, n));
        row("fmt_exits", || printed(true, common, n));
        row("digest_short", || {
            let mut d = Digest::new();
            for _ in 0..n {
                for s in black_box([" ", "12", "QUEUE_SEND", " q", "7", "\n", ""]) {
                    let _ = d.write_str(s);
                }
            }
            fold(d.hash(), d.bytes() as u64)
        });
        row("digest_long", || {
            let mut d = Digest::new();
            for _ in 0..n / 10 {
                let _ = d.write_str(black_box("KAIROS_RESULT StreamBufferInterrupt pass ticks=2001 yields=28 exits=2085 lines=2273\n"));
                let _ = d.write_str(black_box("MOVED_TASK_TO_OVERFLOW_DELAYED_LIST"));
            }
            fold(d.hash(), d.bytes() as u64)
        });
        row("pins_table", || {
            let mut h = BASIS;
            for _ in 0..n / 20 {
                let table = black_box(pins::<Digest>());
                for p in &table {
                    h = fold(h, p.digest ^ p.lines ^ p.bytes as u64);
                }
            }
            h
        });
        row("names", || {
            let mut h = BASIS;
            for _ in 0..n / 20 {
                for s in Scenario::all() {
                    let hit = Scenario::from_name(black_box(s.name()));
                    h = fold(h, hit.map_or(99, |s| s as u64));
                }
                h = fold(
                    h,
                    u64::from(Scenario::from_name(black_box("PollQ-typo")).is_some()),
                );
            }
            h
        });
        hprintln!(
            "PINS {}/{} match the C kernel (tiny: none can)",
            pinned,
            ran
        );
    }
}
#[cfg(not(feature = "smp"))]
use one::all_rows;

#[riscv_rt::entry]
fn main() -> ! {
    let n = if TINY { 100 } else { 10_000 };
    let spin = |n: u64| {
        let mut h = BASIS;
        for i in 0..n {
            h = fold(h, black_box(i));
        }
        h
    };
    row("selfcheck_x1", || spin(n));
    row("selfcheck_x2", || spin(2 * n));
    all_rows();
    pass()
}
