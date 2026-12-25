use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use ui::TerminalSize;

use crate::runner::Signal;

#[derive(Clone, Default)]
pub(crate) struct ChildRecord {
	poll_count: Rc<Cell<usize>>,
	resize_list: Rc<RefCell<Vec<TerminalSize>>>,
	session_kill_list: Rc<RefCell<Vec<Duration>>>,
	signal_list: Rc<RefCell<Vec<(Duration, Signal)>>>,
}

impl ChildRecord {
	pub(crate) fn poll_count(&self) -> usize {
		self.poll_count.get()
	}

	pub(crate) fn polled(&self) {
		self.poll_count.set(self.poll_count().saturating_add(1));
	}

	pub(crate) fn resize_list(&self) -> Vec<TerminalSize> {
		self.resize_list.borrow().clone()
	}

	pub(crate) fn resized(&self, size: TerminalSize) {
		self.resize_list.borrow_mut().push(size);
	}

	pub(crate) fn session_kill_list(&self) -> Vec<Duration> {
		self.session_kill_list.borrow().clone()
	}

	pub(crate) fn session_killed(&self, at: Duration) {
		self.session_kill_list.borrow_mut().push(at);
	}

	pub(crate) fn signal_list(&self) -> Vec<(Duration, Signal)> {
		self.signal_list.borrow().clone()
	}

	pub(crate) fn signaled(&self, at: Duration, signal: Signal) {
		self.signal_list.borrow_mut().push((at, signal));
	}
}
