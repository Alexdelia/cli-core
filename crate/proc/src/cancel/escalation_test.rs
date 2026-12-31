use std::time::Duration;

use clock::{Clock as _, SystemClock};
use jiff::Timestamp;

use super::escalation::Escalation;
use crate::cancel::{LeaderSide, SoftStop, Step, TokenTree};
use crate::runner::Signal;
use crate::signal_source::Interrupt;

#[tokio::test(start_paused = true)]
async fn kill_waits_for_the_terminate_after_exit() {
	let clock = SystemClock::at(Timestamp::UNIX_EPOCH);
	let tree = TokenTree::new();
	tree.kill().cancel();
	let mut escalation = Escalation::new(&tree);
	escalation.child_exited();
	assert_eq!(escalation.due().await, Step::Signal(Signal::Terminate));
	assert!(!escalation.cancelled());
	escalation.sent(Signal::Terminate, false, &clock);
	assert_eq!(escalation.due().await, Step::Signal(Signal::Kill));
	escalation.sent(Signal::Kill, false, &clock);
	assert_eq!(escalation.due().await, Step::StopReading);
	assert_eq!(clock.elapsed(), Duration::from_millis(100));
	assert!(escalation.cancelled());
}

#[tokio::test(start_paused = true)]
async fn soft_terminating_escalation_terminates_on_an_interrupt() {
	let tree = TokenTree::new();
	tree.interrupt(Interrupt::Interrupt);
	let mut escalation = Escalation::new(&tree).stopping_softly(SoftStop::Terminate);
	assert_eq!(escalation.due().await, Step::Signal(Signal::Terminate));
	assert!(escalation.cancelled());
}

#[tokio::test(start_paused = true)]
async fn leader_interrupting_escalation_interrupts_the_leader_then_kills_the_group() {
	let clock = SystemClock::at(Timestamp::UNIX_EPOCH);
	let tree = TokenTree::new();
	tree.interrupt(Interrupt::Interrupt);
	let mut escalation = Escalation::new(&tree).stopping_softly(SoftStop::InterruptLeader);
	assert_eq!(
		escalation.due().await,
		Step::LeaderSignal(Signal::Interrupt, LeaderSide::Leader)
	);
	assert!(escalation.cancelled());
	escalation.sent(Signal::Interrupt, false, &clock);
	assert_eq!(escalation.due().await, Step::Signal(Signal::Kill));
	assert_eq!(clock.elapsed(), Duration::from_secs(5));
}

#[tokio::test(start_paused = true)]
async fn leader_child_interrupting_escalation_interrupts_the_leader_child() {
	let tree = TokenTree::new();
	tree.interrupt(Interrupt::Interrupt);
	let mut escalation = Escalation::new(&tree).stopping_softly(SoftStop::InterruptLeaderChild);
	assert_eq!(
		escalation.due().await,
		Step::LeaderSignal(Signal::Interrupt, LeaderSide::LeaderChild)
	);
}

#[tokio::test(start_paused = true)]
async fn leader_interrupting_escalation_terminates_the_group_on_cancel() {
	for first in [None, Some(Interrupt::Terminate), Some(Interrupt::Hangup)] {
		let tree = TokenTree::new();
		match first {
			Some(interrupt) => tree.interrupt(interrupt),
			None => tree.run().cancel(),
		}
		let mut escalation = Escalation::new(&tree).stopping_softly(SoftStop::InterruptLeader);
		assert_eq!(escalation.due().await, Step::Signal(Signal::Terminate));
	}
}

#[tokio::test(start_paused = true)]
async fn gone_group_stops_reading_on_kill() {
	let clock = SystemClock::at(Timestamp::UNIX_EPOCH);
	let tree = TokenTree::new();
	let mut escalation = Escalation::new(&tree);
	escalation.child_exited();
	assert_eq!(escalation.due().await, Step::Signal(Signal::Terminate));
	escalation.sent(Signal::Terminate, true, &clock);
	tree.kill().cancel();
	assert_eq!(escalation.due().await, Step::StopReading);
	assert_eq!(clock.elapsed(), Duration::ZERO);
	assert!(!escalation.cancelled());
}

#[tokio::test(start_paused = true)]
async fn group_that_is_gone_beside_something_that_still_stops_is_killed_after_the_grace() {
	let clock = SystemClock::at(Timestamp::UNIX_EPOCH);
	let tree = TokenTree::new();
	let mut escalation = Escalation::new(&tree);
	escalation.still_stopping();
	assert!(escalation.running());
	escalation.sent(Signal::Terminate, true, &clock);
	escalation.still_stopping();
	assert!(escalation.graced());
	assert_eq!(escalation.due().await, Step::Signal(Signal::Kill));
}
