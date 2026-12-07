use ui::TaskOutcome;

use crate::signal_source::Interrupt;

#[derive(Debug)]
pub struct SessionEnd<T> {
	pub interrupt: Option<Interrupt>,
	pub outcome: TaskOutcome,
	pub value: T,
}
