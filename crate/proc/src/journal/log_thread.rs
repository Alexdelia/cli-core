use std::iter;
use std::path::{Path, PathBuf, absolute};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::Scope;
use std::time::Duration;

use jiff::Timestamp;
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;
use ui::EventLog;

use super::Journal;
use super::backlog::Backlog;
use super::close_request::CloseRequest;
use super::close_state::CloseState;
use super::closing::Closing;
use super::latch::Latch;
use super::message::Message;
use super::queue_budget::QueueBudget;

pub(crate) struct LogThread {
	sender: Sender<Message>,
	state: CloseState,
}

impl LogThread {
	pub(crate) fn close(
		self,
		at: Timestamp,
		duration: Duration,
		failed: bool,
		abandoned: bool,
	) -> Closing {
		if failed {
			let _raised = self.state.fail();
		}
		if abandoned {
			let _raised = self.state.abandon();
		}
		let (reply, answer) = oneshot::channel();
		let request = CloseRequest::new(at, duration, reply);
		let _unreceived = self.sender.send(Message::Close(request));
		Closing::new(answer, self.state)
	}
}

#[must_use]
pub(crate) fn log_thread<'scope, 'env>(
	scope: &'scope Scope<'scope, 'env>,
	log: EventLog<'env>,
	cancel: CancellationToken,
	limit: usize,
) -> (Journal, LogThread) {
	let (sender, receiver) = mpsc::channel();
	let broken = CancellationToken::new();
	let budget = QueueBudget::new(limit);
	let state = CloseState::new(budget.clone());
	let latch = Latch::new(cancel, broken.clone());
	let backlog = Backlog::new(state.clone());
	let run_dir = absolute_path(log.run_dir());
	let _driver = scope.spawn(move || drive(log, receiver, latch, backlog));
	let journal = Journal::new(sender.clone(), broken, budget, run_dir);
	(journal, LogThread { sender, state })
}

fn absolute_path(path: &Path) -> PathBuf {
	let given = path.to_path_buf();
	absolute(path).unwrap_or(given)
}

fn drive(
	mut log: EventLog<'_>,
	receiver: Receiver<Message>,
	mut latch: Latch,
	mut backlog: Backlog,
) {
	let close = serve(&mut log, &receiver, &mut latch, &mut backlog);
	drop(receiver);
	if let Some(request) = close {
		let outcome = latch.close(log, &request, &mut backlog);
		request.answer(outcome);
	}
}

fn serve(
	log: &mut EventLog<'_>,
	receiver: &Receiver<Message>,
	latch: &mut Latch,
	backlog: &mut Backlog,
) -> Option<CloseRequest> {
	loop {
		let first = receiver.recv().ok()?;
		let close =
			iter::once(first)
				.chain(receiver.try_iter())
				.find_map(|message| match message {
					Message::Ask(request) => {
						latch.ask(log, request);
						None
					}
					Message::Close(request) => Some(request),
					Message::Entry(entry) => {
						latch.apply(log, entry, backlog);
						None
					}
					Message::Flush(done) => {
						latch.flush(log);
						let _unreceived = done.send(());
						None
					}
					Message::HandOver(request) => {
						latch.hand_over(log, request);
						None
					}
					Message::LogPath { reply, task } => {
						latch.flush(log);
						let _unreceived = reply.send(log.log_path(task).map(absolute_path));
						None
					}
				});
		latch.flush(log);
		backlog.release_flushed();
		if close.is_some() {
			return close;
		}
	}
}
