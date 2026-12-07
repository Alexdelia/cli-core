use tokio_util::sync::CancellationToken;
use ui::{EventLog, LogError, TaskOutcome};

use super::ask_request::AskRequest;
use super::backlog::Backlog;
use super::close_request::CloseRequest;
use super::entry::Entry;
use super::hand_over_request::HandOverRequest;

pub(super) struct Latch {
	broken: CancellationToken,
	cancel: CancellationToken,
	closed: bool,
	failure: Option<LogError>,
}

impl Latch {
	pub(super) fn apply(&mut self, log: &mut EventLog<'_>, entry: Entry, backlog: &mut Backlog) {
		if !self.broken.is_cancelled() {
			entry.apply(log, self, backlog);
		}
	}

	pub(super) fn ask(&mut self, log: &mut EventLog<'_>, request: AskRequest) {
		if self.broken.is_cancelled() {
			return;
		}
		let interrupted = || self.cancel.is_cancelled();
		let asked = match request {
			AskRequest::Confirm {
				at,
				question,
				reply,
			} => log.confirm(at, &question, &interrupted).map(|answer| {
				let _unreceived = reply.send(answer);
			}),
			AskRequest::Pick {
				at,
				item_list,
				reply,
			} => log.pick(at, &item_list, &interrupted).map(|answer| {
				let _unreceived = reply.send(answer);
			}),
		};
		self.observe(asked);
	}

	pub(super) fn close(
		mut self,
		mut log: EventLog<'_>,
		request: &CloseRequest,
		backlog: &mut Backlog,
	) -> Result<TaskOutcome, LogError> {
		let verdict = backlog.summarize();
		if verdict.abandoned() {
			let dropped = backlog.dropped_entry(request.at());
			self.apply(&mut log, dropped, backlog);
		}
		self.closed = true;
		match self.failure.take() {
			Some(error @ LogError::Append(_)) => Err(error),
			kept => {
				let outcome = finish(log, request, verdict.failed())?;
				kept.map_or(Ok(outcome), Err)
			}
		}
	}

	fn fail(&mut self, error: LogError) {
		if !self.broken.is_cancelled() {
			self.keep(error);
		}
		self.cancel.cancel();
	}

	pub(super) fn flush(&mut self, log: &mut EventLog<'_>) {
		if !self.broken.is_cancelled() {
			self.observe(log.flush());
		}
	}

	pub(super) fn hand_over(&mut self, log: &mut EventLog<'_>, request: HandOverRequest) {
		if self.broken.is_cancelled() {
			return;
		}
		let handed = log.hand_over(request.at());
		self.observe(handed);
		request.wait_released();
	}

	fn keep(&mut self, error: LogError) {
		if matches!(error, LogError::Append(_)) {
			self.broken.cancel();
			self.failure = Some(error);
		} else {
			let _: &mut LogError = self.failure.get_or_insert(error);
		}
	}

	pub(super) const fn new(cancel: CancellationToken, broken: CancellationToken) -> Self {
		Self {
			broken,
			cancel,
			closed: false,
			failure: None,
		}
	}

	pub(super) fn observe(&mut self, result: Result<(), LogError>) {
		if let Err(error) = result {
			self.fail(error);
		}
	}
}

impl Drop for Latch {
	fn drop(&mut self) {
		if !self.closed {
			self.broken.cancel();
			self.cancel.cancel();
		}
	}
}

fn finish(
	log: EventLog<'_>,
	request: &CloseRequest,
	failed: bool,
) -> Result<TaskOutcome, LogError> {
	if failed {
		log.finish_failed(request.at(), request.duration())
	} else {
		log.finish(request.at(), request.duration())
	}
}
