use std::time::Duration;

use app::Exit;
use proc::Interrupt;

use super::notification_due::{NOTIFY_AFTER, notification_due};

const HUMAN: bool = false;
const AGENT: bool = true;

#[test]
fn notification_due_table() {
	let interrupted = Exit::signaled(Interrupt::Interrupt.number());
	let terminated = Exit::signaled(Interrupt::Terminate.number());
	let just_short = NOTIFY_AFTER.saturating_sub(Duration::from_millis(1));
	let long = NOTIFY_AFTER.saturating_mul(10);
	for (elapsed, exit, agent, expected) in [
		(Duration::ZERO, Exit::Ok, HUMAN, false),
		(just_short, Exit::Ok, HUMAN, false),
		(just_short, Exit::Code(1), HUMAN, false),
		(NOTIFY_AFTER, Exit::Ok, HUMAN, true),
		(NOTIFY_AFTER, Exit::Code(1), HUMAN, true),
		(long, Exit::Ok, HUMAN, true),
		(long, terminated, HUMAN, true),
		(long, interrupted, HUMAN, false),
		(long, Exit::Ok, AGENT, false),
		(long, Exit::Code(1), AGENT, false),
		(long, interrupted, AGENT, false),
	] {
		assert_eq!(
			notification_due(elapsed, exit, agent),
			expected,
			"{elapsed:?} {exit:?} agent={agent}"
		);
	}
}

#[test]
fn notification_waits_one_minute() {
	assert_eq!(NOTIFY_AFTER, Duration::from_secs(60));
}
