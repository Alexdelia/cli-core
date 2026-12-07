use std::time::Duration;

use clock::SystemClock;
use proc::test_support::refused_interrupt::RefusedInterrupt;
use proc::test_support::scripted_interrupt::ScriptedInterrupt;
use proc::{Interrupt, SignalSource as _};
use ui::test_support::captured::captured;
use ui::test_support::preset_mode::PLAIN;
use ui::test_support::run_input::START;

use crate::HeldInterruptSource;
use crate::test_support::paused_watch_setup::paused_watch_setup;

#[test]
fn interrupt_held_by_the_watch_comes_before_the_source_interrupt() {
	let outer = ScriptedInterrupt::new(vec![(Duration::ZERO, Interrupt::Interrupt)]);
	let inner = ScriptedInterrupt::new(vec![(Duration::from_millis(5), Interrupt::Terminate)]);
	let mut captured = captured(None);
	let received = paused_watch_setup(&outer)
		.listening(&mut captured.stdio, PLAIN, |_, watch| {
			let clock = SystemClock::at(START);
			let held = HeldInterruptSource {
				source: &inner,
				watch,
			};
			let mut stream = held.listen(&clock).unwrap();
			let first = watch.completed(async |_| stream.next().await);
			let second = watch.completed(async |_| stream.next().await);
			(first, second, held.window_change(&clock).is_ok())
		})
		.unwrap();
	assert_eq!(
		received,
		(Some(Interrupt::Interrupt), Some(Interrupt::Terminate), true)
	);
}

#[test]
fn held_interrupt_source_debug_shows_its_watch() {
	let source = ScriptedInterrupt::new(Vec::new());
	let mut captured = captured(None);
	let text = paused_watch_setup(&source)
		.listening(&mut captured.stdio, PLAIN, |_, watch| {
			let held = HeldInterruptSource {
				source: &source,
				watch,
			};
			format!("{held:?}")
		})
		.unwrap();
	assert_eq!(
		text,
		"HeldInterruptSource { watch: SignalWatch { received: None, .. }, .. }"
	);
}

#[test]
fn refused_source_refuses_the_held_listen() {
	let outer = ScriptedInterrupt::new(Vec::new());
	let mut captured = captured(None);
	let refused = paused_watch_setup(&outer)
		.listening(&mut captured.stdio, PLAIN, |_, watch| {
			let held = HeldInterruptSource {
				source: &RefusedInterrupt,
				watch,
			};
			held.listen(&SystemClock::at(START)).is_err()
		})
		.unwrap();
	assert!(refused);
}
