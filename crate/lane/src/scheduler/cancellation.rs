use std::future::{Future as _, pending, poll_fn};
use std::task::Poll;
use std::time::Duration;

use clock::Clock;
use futures::future::LocalBoxFuture;
use pipeline::StopSignal;

use crate::runner::{WorkContext, WorkExecutor};
use crate::scheduler::completion::WorkOutcome;
use crate::scheduler::job_state::WorkKey;
use crate::scheduler::resource_state::{AcquireError, AcquireMessage};

#[derive(Clone, Debug)]
pub(crate) struct RunningMessage {
	pub key: WorkKey,
	pub outcome: WorkOutcome,
}

pub(crate) fn acquire_future(
	inner: LocalBoxFuture<'_, AcquireMessage>,
	key: WorkKey,
	stop: StopSignal,
) -> LocalBoxFuture<'_, AcquireMessage> {
	Box::pin(async move {
		let mut acquire = inner;
		let mut stop_wait = Box::pin(stop.stopped());
		poll_fn(|poll_context| {
			if let Poll::Ready(message) = acquire.as_mut().poll(poll_context) {
				return Poll::Ready(message);
			}
			if stop_wait.as_mut().poll(poll_context).is_ready() {
				return Poll::Ready(AcquireMessage {
					key: WorkKey::new(key.job_id.clone(), key.work_id.clone()),
					result: Err(AcquireError::Cancelled),
				});
			}
			Poll::Pending
		})
		.await
	})
}

pub(crate) fn execution_future<'run>(
	executor: &'run dyn WorkExecutor,
	clock: &'run dyn Clock,
	work_context: WorkContext,
	key: WorkKey,
	stop: StopSignal,
	timeout: Option<Duration>,
) -> LocalBoxFuture<'run, RunningMessage> {
	Box::pin(async move {
		let mut executed = executor.execute(work_context);
		let mut stop_wait = Box::pin(stop.stopped());
		let deadline_future: LocalBoxFuture<'run, ()> = match timeout {
			Some(duration) => clock.sleep(duration),
			None => Box::pin(pending()),
		};
		let mut deadline = deadline_future;
		poll_fn(|poll_context| {
			if let Poll::Ready(outcome) = executed.as_mut().poll(poll_context) {
				return Poll::Ready(RunningMessage {
					key: WorkKey::new(key.job_id.clone(), key.work_id.clone()),
					outcome,
				});
			}
			if stop_wait.as_mut().poll(poll_context).is_ready() {
				return Poll::Ready(RunningMessage {
					key: WorkKey::new(key.job_id.clone(), key.work_id.clone()),
					outcome: WorkOutcome::Cancelled,
				});
			}
			if deadline.as_mut().poll(poll_context).is_ready() {
				return Poll::Ready(RunningMessage {
					key: WorkKey::new(key.job_id.clone(), key.work_id.clone()),
					outcome: WorkOutcome::TimedOut,
				});
			}
			Poll::Pending
		})
		.await
	})
}
