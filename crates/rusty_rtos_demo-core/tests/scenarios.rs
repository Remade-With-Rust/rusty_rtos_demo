//! The scenario list is the whole corpus: `Scenario::all()`, the names and
//! the pin table name the same scenarios.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use rusty_rtos_demo_core::Scenario;
use rusty_rtos_demo_core::pins::{Digest, pins};

/// One more than the largest number [`place`] hands out.
const COUNT: usize = 26;

/// Where a scenario is ticked off. No wildcard arm: a scenario added to the
/// enum does not compile here until it has a place, and the test below then
/// fails until [`Scenario::all`] has it too. Raise [`COUNT`] with it.
fn place(scenario: Scenario) -> usize {
    match scenario {
        Scenario::Dynamic => 0,
        Scenario::PollQ => 1,
        Scenario::BlockQ => 2,
        Scenario::SemTest => 3,
        Scenario::CountSem => 4,
        Scenario::RecMutex => 5,
        Scenario::BlockTim => 6,
        Scenario::AbortDelay => 7,
        Scenario::Death => 8,
        Scenario::QPeek => 9,
        Scenario::GenQTest => 10,
        Scenario::QOverwrite => 11,
        Scenario::QSetPoll => 12,
        Scenario::IntSem => 13,
        Scenario::SbInt => 14,
        Scenario::StreamBuffer => 15,
        Scenario::TaskNotify => 16,
        Scenario::TimerDemo => 17,
        Scenario::EventGroups => 18,
        Scenario::MbAmp => 19,
        Scenario::MessageBuffer => 20,
        Scenario::IntQueue => 21,
        Scenario::QueueSet => 22,
        Scenario::ApiSweep => 23,
        Scenario::PollQTyped => 24,
        Scenario::PollQAsync => 25,
    }
}

#[test]
fn all_is_every_scenario_once() {
    assert!(
        Scenario::all().iter().all(|s| place(*s) < COUNT),
        "raise COUNT"
    );
    let listed = |at: usize| Scenario::all().iter().filter(|s| place(**s) == at).count();
    let wrong: Vec<usize> = (0..COUNT).filter(|&at| listed(at) != 1).collect();
    assert!(
        wrong.is_empty(),
        "not listed exactly once, by `place`: {wrong:?}"
    );
}

#[test]
fn a_name_finds_its_own_scenario() {
    for scenario in Scenario::all() {
        assert_eq!(Scenario::from_name(scenario.name()), Some(*scenario));
    }
}

#[test]
fn every_pinned_scenario_is_listed() {
    for pin in &pins::<Digest>() {
        assert!(
            Scenario::all().iter().any(|s| s.name() == pin.name),
            "{} is pinned and not listed",
            pin.name
        );
    }
}
