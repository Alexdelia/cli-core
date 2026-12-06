use jiff::Timestamp;

use super::resize_listener::ResizeListener;
use crate::event::TerminalSize;
use crate::throttle::Throttle;

pub(super) struct SizeWatch {
	listener_list: Vec<ResizeListener>,
	poll: Option<Throttle>,
	size: Option<TerminalSize>,
}

impl SizeWatch {
	pub(super) fn changed(&mut self, polled: Option<TerminalSize>) -> Option<TerminalSize> {
		let size = polled.filter(|size| Some(*size) != self.size)?;
		self.size = Some(size);
		for listener in &mut self.listener_list {
			listener(size);
		}
		Some(size)
	}

	pub(super) fn due(&mut self, now: Timestamp) -> bool {
		let Some(poll) = self.poll.as_mut().filter(|poll| poll.due(now)) else {
			return false;
		};
		poll.mark(now);
		true
	}

	pub(super) fn listen(&mut self, listener: ResizeListener) {
		self.listener_list.push(listener);
	}

	pub(super) const fn mark(&mut self, now: Timestamp) -> bool {
		let Some(poll) = self.poll.as_mut() else {
			return false;
		};
		poll.mark(now);
		true
	}

	pub(super) fn new(window: Option<TerminalSize>, at: Timestamp) -> Self {
		let mut poll = Throttle::default();
		poll.mark(at);
		Self {
			listener_list: Vec::new(),
			poll: window.map(|_size| poll),
			size: window,
		}
	}

	pub(super) const fn size(&self) -> Option<TerminalSize> {
		self.size
	}
}
