use std::cell::RefCell;
use std::iter;
use std::task::Poll;
use std::time::Duration;

use app::Exit;
use clock::Clock;
use proc::test_support::scripted_interrupt::ScriptedInterrupt;
use proc::{Interrupt, SignalSource};
use ui::Stdio;
use ui::test_support::captured::captured;
use ui::test_support::preset_mode::PLAIN;

use crate::SignalWatch;
use crate::test_support::paused_watch_setup::paused_watch_setup;
use crate::test_support::polled_interrupt::PolledInterrupt;

const WORK_TIME: Duration = Duration::from_secs(1);

async fn slept(_: &mut Stdio, clock: &dyn Clock) -> &'static str {
	clock.sleep(WORK_TIME).await;
	"slept"
}

fn watching<T>(source: &dyn SignalSource, body: impl FnOnce(&SignalWatch<'_>) -> T) -> T {
	let mut captured = captured(None);
	paused_watch_setup(source)
		.listening(&mut captured.stdio, PLAIN, |_, watch| body(watch))
		.unwrap()
}

fn checked(watch: &SignalWatch<'_>, check_count: usize) -> (Option<Interrupt>, Vec<bool>) {
	let mut captured = captured(None);
	let seen = RefCell::new(Vec::new());
	let received = watch.watched(&mut captured.stdio, &mut |_, interrupted| {
		seen.borrow_mut()
			.extend(iter::repeat_with(interrupted).take(check_count));
	});
	(received, seen.into_inner())
}

#[test]
fn quiet_check_goes_on_until_the_signal() {
	let source = PolledInterrupt::new(vec![
		Poll::Pending,
		Poll::Ready(None),
		Poll::Ready(Some(Interrupt::Terminate)),
	]);
	let (received, seen) = watching(&source, |watch| checked(watch, 3));
	assert_eq!(received, Some(Interrupt::Terminate));
	assert_eq!(seen, [false, true, true]);
}

#[test]
fn pending_timer_lets_paused_time_advance() {
	let source = ScriptedInterrupt::new(vec![(Duration::from_millis(3), Interrupt::Hangup)]);
	let (received, seen) = watching(&source, |watch| checked(watch, 5));
	assert_eq!(received, Some(Interrupt::Hangup));
	assert!(seen.starts_with(&[false, false]), "{seen:?}");
	assert_eq!(seen.last(), Some(&true));
}

#[test]
fn work_without_a_check_receives_nothing() {
	let source = ScriptedInterrupt::new(vec![(Duration::ZERO, Interrupt::Terminate)]);
	let (received, seen) = watching(&source, |watch| checked(watch, 0));
	assert_eq!(received, None);
	assert!(seen.is_empty(), "{seen:?}");
}

#[test]
fn a_signal_left_by_one_work_reaches_the_next() {
	let source = ScriptedInterrupt::new(vec![(Duration::ZERO, Interrupt::Hangup)]);
	let (first, later, next) = watching(&source, |watch| {
		let (first, _) = checked(watch, 0);
		let (later, _) = checked(watch, 1);
		(first, later, watch.checked())
	});
	assert_eq!((first, later), (None, Some(Interrupt::Hangup)));
	assert_eq!(next, Err(Exit::Code(129)));
}

#[test]
fn quiet_check_lets_the_work_go_on() {
	let source = ScriptedInterrupt::new(vec![(Duration::from_secs(1), Interrupt::Interrupt)]);
	let (received, next) = watching(&source, |watch| (checked(watch, 1).0, watch.checked()));
	assert_eq!((received, next), (None, Ok(())));
}

#[test]
fn interruptible_work_runs_to_its_end_without_a_signal() {
	let source = ScriptedInterrupt::new(Vec::new());
	let mut captured = captured(None);
	let done = watching(&source, |watch| {
		watch.interruptible(&mut captured.stdio, slept)
	});
	assert_eq!(done, Ok("slept"));
}

#[test]
fn signal_stops_interruptible_work() {
	let source = ScriptedInterrupt::new(vec![(Duration::from_millis(1), Interrupt::Terminate)]);
	let mut captured = captured(None);
	let done = watching(&source, |watch| {
		watch.interruptible(&mut captured.stdio, slept)
	});
	assert_eq!(done, Err(Exit::Code(143)));
}

#[test]
fn signal_during_completed_work_waits_for_the_next_interruptible() {
	let source = ScriptedInterrupt::new(vec![
		(Duration::from_millis(1), Interrupt::Interrupt),
		(Duration::from_millis(2), Interrupt::Interrupt),
	]);
	let mut captured = captured(None);
	let (done, next, elapsed) = watching(&source, |watch| {
		let done = watch.completed(async |clock| {
			clock.sleep(WORK_TIME).await;
			clock.elapsed()
		});
		let next = watch.interruptible(&mut captured.stdio, slept);
		(done, next, watch.completed(async |clock| clock.elapsed()))
	});
	assert_eq!(done, WORK_TIME);
	assert_eq!(next, Err(Exit::Code(130)));
	assert_eq!(elapsed, WORK_TIME);
}

#[test]
fn signal_received_by_a_check_stops_interruptible_work_before_it_starts() {
	let source = ScriptedInterrupt::new(vec![(Duration::ZERO, Interrupt::Interrupt)]);
	let mut captured = captured(None);
	let done = watching(&source, |watch| {
		let (_received, _seen) = checked(watch, 1);
		watch.interruptible(&mut captured.stdio, slept)
	});
	assert_eq!(done, Err(Exit::Code(130)));
}
