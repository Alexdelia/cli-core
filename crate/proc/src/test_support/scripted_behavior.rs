use std::time::Duration;

use super::scripted_group::ScriptedGroup;
use crate::runner::Signal;

#[derive(Clone, Copy, Default)]
pub(crate) struct ScriptedBehavior {
	fails_resize: bool,
	floods_until: Option<Duration>,
	group: ScriptedGroup,
	holds_output_open: bool,
	ignored_signal: Option<Signal>,
	leaves_until: Option<Duration>,
	pid: Option<u32>,
}

impl ScriptedBehavior {
	pub(crate) const fn failing_resize(mut self) -> Self {
		self.fails_resize = true;
		self
	}

	pub(crate) const fn fails_resize(&self) -> bool {
		self.fails_resize
	}

	pub(crate) const fn flooding_until(mut self, until: Duration) -> Self {
		self.floods_until = Some(until);
		self
	}

	pub(crate) const fn floods_until(&self) -> Option<Duration> {
		self.floods_until
	}

	pub(crate) const fn group(&self) -> ScriptedGroup {
		self.group
	}

	pub(crate) const fn holding_output_open(mut self) -> Self {
		self.holds_output_open = true;
		self
	}

	pub(crate) const fn holds_output_open(&self) -> bool {
		self.holds_output_open
	}

	pub(crate) const fn ignored_signal(&self) -> Option<Signal> {
		self.ignored_signal
	}

	pub(crate) const fn ignoring(mut self, signal: Signal) -> Self {
		self.ignored_signal = Some(signal);
		self
	}

	pub(crate) const fn in_group(mut self, group: ScriptedGroup) -> Self {
		self.group = group;
		self
	}

	pub(crate) const fn leaves_until(&self) -> Option<Duration> {
		self.leaves_until
	}

	pub(crate) const fn leaving_until(mut self, until: Duration) -> Self {
		self.leaves_until = Some(until);
		self
	}

	pub(crate) const fn pid(&self) -> Option<u32> {
		self.pid
	}

	pub(crate) const fn stop_flooding(&mut self) {
		self.floods_until = None;
	}

	pub(crate) const fn with_pid(mut self, pid: u32) -> Self {
		self.pid = Some(pid);
		self
	}
}
