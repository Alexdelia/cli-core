use std::time::Duration;

use jiff::Timestamp;
use tokio::sync::oneshot::Sender;
use ui::{LogError, TaskOutcome};

pub(super) struct CloseRequest {
	at: Timestamp,
	duration: Duration,
	reply: Sender<Result<TaskOutcome, LogError>>,
}

impl CloseRequest {
	pub(super) fn answer(self, outcome: Result<TaskOutcome, LogError>) {
		let _unreceived = self.reply.send(outcome);
	}

	pub(super) const fn at(&self) -> Timestamp {
		self.at
	}

	pub(super) const fn duration(&self) -> Duration {
		self.duration
	}

	pub(super) const fn new(
		at: Timestamp,
		duration: Duration,
		reply: Sender<Result<TaskOutcome, LogError>>,
	) -> Self {
		Self {
			at,
			duration,
			reply,
		}
	}
}
