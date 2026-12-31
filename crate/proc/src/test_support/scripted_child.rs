use std::cell::RefCell;
use std::fmt::{self, Debug, Formatter};
use std::os::fd::OwnedFd;
use std::rc::Rc;
use std::time::Duration;

use clock::Clock;
use ui::{ChildExit, ChildLine, Stream, TerminalSize};

use super::child_chunk::{child_chunk, partial_chunk};
use super::child_record::ChildRecord;
use super::running_child::RunningChild;
use super::scripted_behavior::ScriptedBehavior;
use super::scripted_group::ScriptedGroup;
use crate::runner::{ChildChunk, ChildEvent, Signal};

#[derive(Clone, Default)]
pub struct ScriptedChild {
	behavior: ScriptedBehavior,
	event_list: Vec<(Duration, ChildEvent)>,
	input: Rc<RefCell<Option<OwnedFd>>>,
	record: ChildRecord,
}

impl Debug for ScriptedChild {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("ScriptedChild")
			.field("event_count", &self.event_list.len())
			.finish_non_exhaustive()
	}
}

impl ScriptedChild {
	#[must_use]
	pub fn bytes(mut self, offset: Duration, stream: Stream, byte_list: &[u8]) -> Self {
		let bytes = ChildEvent::Bytes {
			byte_list: byte_list.to_vec(),
			stream,
		};
		self.event_list.push((offset, bytes));
		self
	}

	#[must_use]
	pub fn chunk(mut self, offset: Duration, stream: Stream, text_list: &[&str]) -> Self {
		let chunk = ChildEvent::Chunk(child_chunk(stream, text_list));
		self.event_list.push((offset, chunk));
		self
	}

	#[must_use]
	pub fn chunk_with_partial(
		mut self,
		offset: Duration,
		stream: Stream,
		text_list: &[&str],
		partial: &str,
	) -> Self {
		let chunk = ChildChunk {
			partial: Some(ChildLine::new(partial)),
			..child_chunk(stream, text_list)
		};
		self.event_list.push((offset, ChildEvent::Chunk(chunk)));
		self
	}

	#[must_use]
	pub fn exit(mut self, offset: Duration, exit: Option<ChildExit>) -> Self {
		self.event_list.push((offset, ChildEvent::Exited(exit)));
		self
	}

	#[must_use]
	pub const fn failing_resize(mut self) -> Self {
		self.behavior = self.behavior.failing_resize();
		self
	}

	#[must_use]
	pub const fn flooding_until(mut self, until: Duration) -> Self {
		self.behavior = self.behavior.flooding_until(until);
		self
	}

	#[must_use]
	pub const fn holding_output_open(mut self) -> Self {
		self.behavior = self.behavior.holding_output_open();
		self
	}

	#[must_use]
	pub const fn ignoring_interrupt(mut self) -> Self {
		self.behavior = self.behavior.ignoring(Signal::Interrupt);
		self
	}

	#[must_use]
	pub const fn ignoring_terminate(mut self) -> Self {
		self.behavior = self.behavior.ignoring(Signal::Terminate);
		self
	}

	#[must_use]
	pub const fn leaving_until(mut self, until: Duration) -> Self {
		self.behavior = self.behavior.leaving_until(until);
		self
	}

	#[must_use]
	pub fn partial(mut self, offset: Duration, stream: Stream, text: &str) -> Self {
		let chunk = ChildEvent::Chunk(partial_chunk(stream, text));
		self.event_list.push((offset, chunk));
		self
	}

	#[must_use]
	pub fn poll_count(&self) -> usize {
		self.record.poll_count()
	}

	#[must_use]
	pub fn raw(mut self, offset: Duration, byte_list: &[u8]) -> Self {
		self.event_list
			.push((offset, ChildEvent::Raw(byte_list.to_vec())));
		self
	}

	#[must_use]
	pub fn read_failure(mut self, offset: Duration, stream: Stream, message: &str) -> Self {
		let failure = ChildEvent::ReadFailed {
			stream,
			message: message.to_owned(),
		};
		self.event_list.push((offset, failure));
		self
	}

	#[must_use]
	pub fn resize_list(&self) -> Vec<TerminalSize> {
		self.record.resize_list()
	}

	#[must_use]
	pub fn session_kill_list(&self) -> Vec<Duration> {
		self.record.session_kill_list()
	}

	#[must_use]
	pub fn signal_list(&self) -> Vec<(Duration, Signal)> {
		self.record.signal_list()
	}

	pub(crate) fn start<'clock>(&self, clock: &'clock dyn Clock) -> RunningChild<'clock> {
		RunningChild::new(
			clock,
			self.event_list.iter().cloned().collect(),
			self.behavior,
			self.record.clone(),
			Rc::clone(&self.input),
		)
	}

	#[must_use]
	pub fn taking_input(self, input: OwnedFd) -> Self {
		let _replaced: Option<OwnedFd> = self.input.replace(Some(input));
		self
	}

	#[must_use]
	pub const fn with_group_gone(mut self) -> Self {
		self.behavior = self.behavior.in_group(ScriptedGroup::Gone);
		self
	}

	#[must_use]
	pub const fn with_lingering_group(mut self) -> Self {
		self.behavior = self.behavior.in_group(ScriptedGroup::Lingers);
		self
	}

	#[must_use]
	pub const fn with_pid(mut self, pid: u32) -> Self {
		self.behavior = self.behavior.with_pid(pid);
		self
	}
}
