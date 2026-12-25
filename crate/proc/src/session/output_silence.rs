use std::cell::RefCell;
use std::time::Duration;

use tokio::sync::Notify;
use ui::TaskId;

use super::session_handle::Session;
use super::silence::SILENCE;
use crate::runner::LocalFuture;

#[derive(Default)]
pub(super) struct OutputSilence {
	due_list: RefCell<Vec<(TaskId, Duration)>>,
	restarted: Notify,
}

impl OutputSilence {
	fn end(&self, id: TaskId, due: Duration) -> bool {
		let mut due_list = self.due_list.borrow_mut();
		let count = due_list.len();
		due_list.retain(|entry| *entry != (id, due));
		due_list.len() < count
	}

	pub(super) fn forget(&self, id: TaskId) {
		self.due_list.borrow_mut().retain(|entry| entry.0 != id);
	}

	fn next(&self) -> Option<(TaskId, Duration)> {
		self.due_list.borrow().first().copied()
	}

	pub(super) fn restart(&self, id: TaskId, now: Duration) {
		self.forget(id);
		self.due_list
			.borrow_mut()
			.push((id, now.saturating_add(SILENCE)));
		self.restarted.notify_one();
	}
}

pub(super) fn tick_after_output<'session>(
	session: &'session Session<'_>,
) -> LocalFuture<'session, ()> {
	let clock = session.clock();
	let silence = session.output_silence();
	Box::pin(async move {
		loop {
			if let Some((id, due)) = silence.next() {
				clock.sleep_until(due).await;
				if silence.end(id, due) {
					session.journal().tick(clock.now(), id);
				}
			} else {
				silence.restarted.notified().await;
			}
		}
	})
}
