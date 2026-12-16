use std::collections::BTreeMap;
use std::future::{pending, poll_fn};
use std::task::{Context, Poll};

use futures::future::LocalBoxFuture;
use pipeline::StopSignal;

use crate::scheduler::cancellation::RunningMessage;
use crate::scheduler::job_state::WorkKey;
use crate::scheduler::readiness_state::ReadinessMessage;
use crate::scheduler::resource_state::AcquireMessage;

#[derive(Debug)]
pub(crate) enum SchedulerMessage {
	Acquire(AcquireMessage),
	Readiness(ReadinessMessage),
	Running(RunningMessage),
	Stalled,
	Stop,
}

pub(crate) fn next_message<'run, 'maps>(
	acquire_map: &'maps mut BTreeMap<WorkKey, LocalBoxFuture<'run, AcquireMessage>>,
	readiness_map: &'maps mut BTreeMap<WorkKey, LocalBoxFuture<'run, ReadinessMessage>>,
	running_map: &'maps mut BTreeMap<WorkKey, LocalBoxFuture<'run, RunningMessage>>,
	stop: Option<&'maps StopSignal>,
) -> LocalBoxFuture<'maps, SchedulerMessage> {
	Box::pin(async move {
		if acquire_map.is_empty() && readiness_map.is_empty() && running_map.is_empty() {
			return SchedulerMessage::Stalled;
		}
		let mut stop_future: LocalBoxFuture<'_, ()> = match stop {
			Some(stop_signal) => Box::pin(stop_signal.stopped()),
			None => Box::pin(pending()),
		};
		poll_fn(|poll_context| {
			if let Some((key, message)) = poll_map(acquire_map, poll_context) {
				drop(acquire_map.remove(&key));
				return Poll::Ready(SchedulerMessage::Acquire(message));
			}
			if let Some((key, message)) = poll_map(running_map, poll_context) {
				drop(running_map.remove(&key));
				return Poll::Ready(SchedulerMessage::Running(message));
			}
			if let Some((key, message)) = poll_map(readiness_map, poll_context) {
				drop(readiness_map.remove(&key));
				return Poll::Ready(SchedulerMessage::Readiness(message));
			}
			if stop_future.as_mut().poll(poll_context).is_ready() {
				return Poll::Ready(SchedulerMessage::Stop);
			}
			Poll::Pending
		})
		.await
	})
}

fn poll_map<Message>(
	map: &mut BTreeMap<WorkKey, LocalBoxFuture<'_, Message>>,
	poll_context: &mut Context<'_>,
) -> Option<(WorkKey, Message)> {
	for (key, future) in map.iter_mut() {
		if let Poll::Ready(message) = future.as_mut().poll(poll_context) {
			return Some((key.clone(), message));
		}
	}
	None
}
