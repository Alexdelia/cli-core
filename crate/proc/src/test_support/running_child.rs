use std::cell::RefCell;
use std::collections::VecDeque;
use std::future;
use std::io;
use std::os::fd::OwnedFd;
use std::rc::Rc;
use std::time::Duration;

use clock::Clock;
use rustix::io::Errno;
use tokio::task::consume_budget;
use ui::{ChildExit, Stream, TerminalSize};

use super::child_chunk::child_chunk;
use super::child_record::ChildRecord;
use super::scripted_behavior::ScriptedBehavior;
use super::scripted_group::ScriptedGroup;
use crate::runner::{Child, ChildEvent, Leftover, LocalFuture, Signal};

pub(crate) const LEFT_PID: u32 = 4711;

pub(crate) struct RunningChild<'clock> {
	behavior: ScriptedBehavior,
	clock: &'clock dyn Clock,
	event_list: VecDeque<(Duration, ChildEvent)>,
	exited: bool,
	input: Rc<RefCell<Option<OwnedFd>>>,
	killed: bool,
	origin: Duration,
	record: ChildRecord,
}

impl<'clock> RunningChild<'clock> {
	fn floods(&self) -> bool {
		self.behavior
			.floods_until()
			.is_some_and(|until| self.clock.elapsed() < self.origin.saturating_add(until))
	}

	fn is_running(&self) -> bool {
		let exit_ahead = self
			.event_list
			.iter()
			.any(|entry| matches!(entry.1, ChildEvent::Exited(_)));
		exit_ahead || (!self.exited && self.floods())
	}

	fn leaves(&self) -> bool {
		self.behavior
			.leaves_until()
			.is_some_and(|until| self.clock.elapsed() < self.origin.saturating_add(until))
	}

	pub(crate) fn new(
		clock: &'clock dyn Clock,
		event_list: VecDeque<(Duration, ChildEvent)>,
		behavior: ScriptedBehavior,
		record: ChildRecord,
		input: Rc<RefCell<Option<OwnedFd>>>,
	) -> Self {
		Self {
			clock,
			origin: clock.elapsed(),
			event_list,
			behavior,
			record,
			input,
			exited: false,
			killed: false,
		}
	}

	fn pop(&mut self) -> Option<ChildEvent> {
		let event = self.event_list.pop_front().map(|(_, event)| event);
		self.exited |= matches!(event, Some(ChildEvent::Exited(_)));
		event
	}
}

impl Child for RunningChild<'_> {
	fn group_alive(&self) -> bool {
		self.behavior.group() == ScriptedGroup::Lingers && !self.killed
	}

	fn has_exited(&mut self) -> bool {
		let offset = self.clock.elapsed().saturating_sub(self.origin);
		self.exited
			|| self
				.event_list
				.iter()
				.any(|entry| entry.0 <= offset && matches!(entry.1, ChildEvent::Exited(_)))
	}

	fn kill_session(&mut self) {
		self.record.session_killed(self.clock.elapsed());
	}

	fn leftover<'child>(
		&'child mut self,
		_session_list: &'child [u32],
	) -> LocalFuture<'child, Vec<Leftover>> {
		let left = Leftover {
			name: "left".into(),
			pid: LEFT_PID,
		};
		let left_list = self.leaves().then_some(left).into_iter().collect();
		Box::pin(future::ready(left_list))
	}

	fn next(&mut self) -> LocalFuture<'_, Option<ChildEvent>> {
		Box::pin(async move {
			self.record.polled();
			match self.event_list.front().map(|entry| entry.0) {
				Some(offset) => {
					let due = self
						.origin
						.saturating_add(offset)
						.saturating_sub(self.clock.elapsed());
					self.clock.sleep(due).await;
					self.pop()
				}
				None if self.floods() => {
					consume_budget().await;
					Some(ChildEvent::Chunk(child_chunk(Stream::Stdout, &["y"])))
				}
				None if self.behavior.holds_output_open() => future::pending().await,
				None => None,
			}
		})
	}

	fn noted_alive(&self) -> bool {
		self.leaves()
	}

	fn pid(&self) -> Option<u32> {
		self.behavior.pid()
	}

	fn resize(&mut self, size: TerminalSize) -> io::Result<()> {
		self.record.resized(size);
		if self.behavior.fails_resize() {
			return Err(io::Error::from(Errno::NOTTY));
		}
		Ok(())
	}

	fn signal(&mut self, signal: Signal) -> io::Result<()> {
		let now = self.clock.elapsed();
		self.record.signaled(now, signal);
		self.killed |= signal == Signal::Kill;
		if self.behavior.group() == ScriptedGroup::Gone {
			return Err(io::Error::from(Errno::SRCH));
		}
		let ignored = self.behavior.ignored_signal() == Some(signal);
		if !ignored && self.is_running() {
			let exit = ChildEvent::Exited(Some(ChildExit::Signal(signal.number())));
			self.event_list = VecDeque::from([(now.saturating_sub(self.origin), exit)]);
			self.behavior.stop_flooding();
		}
		Ok(())
	}

	fn take_input(&mut self) -> Option<OwnedFd> {
		self.input.borrow_mut().take()
	}
}
