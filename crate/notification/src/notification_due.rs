use std::time::Duration;

use app::Exit;
use proc::Interrupt;

pub const NOTIFY_AFTER: Duration = Duration::from_mins(1);

#[must_use]
pub fn notification_due(elapsed: Duration, exit: Exit, agent: bool) -> bool {
	let interrupted = exit == Exit::signaled(Interrupt::Interrupt.number());
	elapsed >= NOTIFY_AFTER && !interrupted && !agent
}
