use std::panic;

use tokio::sync::oneshot::Receiver;
use ui::{LogError, TaskOutcome};

use super::close_state::CloseState;

pub(crate) const LOG_THREAD_PANICKED: &str = "log thread panicked";

pub(crate) struct Closing {
	answer: Receiver<Result<TaskOutcome, LogError>>,
	state: CloseState,
}

impl Closing {
	pub(crate) fn abandon_output(&self) -> bool {
		self.state.abandon()
	}

	pub(crate) fn fail(&self) -> bool {
		self.state.fail()
	}

	pub(super) const fn new(
		answer: Receiver<Result<TaskOutcome, LogError>>,
		state: CloseState,
	) -> Self {
		Self { answer, state }
	}

	pub(crate) async fn outcome(&mut self) -> Result<TaskOutcome, LogError> {
		(&mut self.answer).await.unwrap_or_else(log_thread_panicked)
	}
}

fn log_thread_panicked<T, E>(_: E) -> T {
	panic::resume_unwind(Box::new(LOG_THREAD_PANICKED))
}
