use std::future::{Future as _, pending, poll_fn};
use std::task::Poll;
use std::time::Duration;

use clock::Clock;
use futures::future::LocalBoxFuture;
use pipeline::StopSignal;

use crate::Readiness;
use crate::scheduler::job_state::WorkKey;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReadinessError {
	Cancelled,
	Failed(String),
	TimedOut,
}

pub trait ReadinessProbe {
	fn wait(&self, readiness: Readiness) -> LocalBoxFuture<'_, Result<Readiness, ReadinessError>>;
}

#[derive(Clone, Debug)]
pub(crate) struct ReadinessMessage {
	pub key: WorkKey,
	pub result: Result<Readiness, ReadinessError>,
}

pub(crate) fn wait_future<'run>(
	probe: Option<&'run dyn ReadinessProbe>,
	clock: &'run dyn Clock,
	key: WorkKey,
	readiness: Readiness,
	stop: StopSignal,
	timeout: Option<Duration>,
) -> LocalBoxFuture<'run, ReadinessMessage> {
	let Some(active_probe) = probe else {
		return Box::pin(async move {
			ReadinessMessage {
				key,
				result: Err(ReadinessError::Failed(
					"no readiness probe configured".to_owned(),
				)),
			}
		});
	};
	Box::pin(async move {
		let mut waited = active_probe.wait(readiness);
		let mut stop_wait = Box::pin(stop.stopped());
		let deadline_future: LocalBoxFuture<'run, ()> = match timeout {
			Some(duration) => clock.sleep(duration),
			None => Box::pin(pending()),
		};
		let mut deadline = deadline_future;
		poll_fn(|poll_context| {
			if let Poll::Ready(result) = waited.as_mut().poll(poll_context) {
				return Poll::Ready(ReadinessMessage {
					key: WorkKey::new(key.job_id.clone(), key.work_id.clone()),
					result,
				});
			}
			if stop_wait.as_mut().poll(poll_context).is_ready() {
				return Poll::Ready(ReadinessMessage {
					key: WorkKey::new(key.job_id.clone(), key.work_id.clone()),
					result: Err(ReadinessError::Cancelled),
				});
			}
			if deadline.as_mut().poll(poll_context).is_ready() {
				return Poll::Ready(ReadinessMessage {
					key: WorkKey::new(key.job_id.clone(), key.work_id.clone()),
					result: Err(ReadinessError::TimedOut),
				});
			}
			Poll::Pending
		})
		.await
	})
}
