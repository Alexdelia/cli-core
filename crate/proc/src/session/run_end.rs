use std::ops::ControlFlow;

use clock::Clock;

use super::group_probe::GroupProbe;
use super::leftover_end::{LeftoverEnd, LeftoverSight};
use super::open_task::OpenTask;
use super::run_stop::RunStop;
use super::stop_signal::{
	is_everything_gone_at, is_group_gone_at, is_still_stopping, stops_what_is_new,
};
use super::task_outcome::stopped as stopped_reading;
use crate::cancel::{Escalation, Step};
use crate::runner::{Child, LocalFuture, Signal};

pub(super) struct RunEnd<'session> {
	pub clock: &'session dyn Clock,
	pub escalation: Escalation<'session>,
	pub is_quiet: bool,
	pub leftover: LeftoverEnd<'session>,
	pub probe: GroupProbe,
	pub stop: Option<RunStop>,
}

impl RunEnd<'_> {
	fn forced(&self) -> bool {
		self.stop.is_some() || self.escalation.cancelled()
	}

	pub(super) fn goes_on<'end>(
		&'end mut self,
		child: &'end mut dyn Child,
	) -> LocalFuture<'end, bool> {
		Box::pin(async move {
			let goes_on = self.leftover.in_its_moment()
				|| is_still_stopping(child)
				|| (self.escalation.graced()
					&& self.owns_leftover()
					&& stops_what_is_new(child).await);
			if goes_on {
				self.probe.restart(self.clock);
			}
			goes_on
		})
	}

	pub(super) fn has_begun(&self) -> bool {
		self.escalation.graced() || self.leftover.in_its_moment()
	}

	pub(super) fn leader_ended<'end>(
		&'end mut self,
		child: &'end mut dyn Child,
	) -> LocalFuture<'end, ()> {
		Box::pin(async move {
			if !self.forced() {
				let sight = self.leftover.leader_ended(child, self.clock).await;
				self.leftover_seen(sight, child);
				return;
			}
			if self.owns_leftover() {
				self.leftover.tell_session(child);
				if stops_what_is_new(child).await {
					self.escalation.still_stopping();
				}
			}
		})
	}

	pub(super) fn leftover_due<'end>(
		&'end mut self,
		child: &'end mut dyn Child,
	) -> LocalFuture<'end, ControlFlow<()>> {
		Box::pin(async move {
			let sight = self.leftover.look(child, self.clock).await;
			self.leftover_seen(sight, child);
			if sight == LeftoverSight::Gone && self.probe.waiting() {
				ControlFlow::Break(())
			} else {
				ControlFlow::Continue(())
			}
		})
	}

	fn leftover_seen(&mut self, sight: LeftoverSight, child: &mut dyn Child) {
		if sight == LeftoverSight::Left {
			let is_gone = is_everything_gone_at(child, Signal::Terminate);
			self.escalation.sent(Signal::Terminate, is_gone, self.clock);
		}
	}

	pub(super) fn owns_leftover(&self) -> bool {
		let owns_cancelled = self.is_quiet || self.leftover.is_ended();
		self.stop.is_some()
			|| self.leftover.has_told()
			|| (owns_cancelled && self.escalation.cancelled())
	}

	fn signal<'end>(
		&'end mut self,
		signal: Signal,
		child: &'end mut dyn Child,
	) -> LocalFuture<'end, ()> {
		Box::pin(async move {
			let forced = self.forced();
			let owns = self.owns_leftover();
			if forced {
				child.session_noted(signal).await;
			}
			let is_gone = if owns && signal != Signal::Kill {
				is_everything_gone_at(child, signal)
			} else {
				is_group_gone_at(child, signal)
			};
			if (forced || owns) && signal == Signal::Kill {
				child.session_ended().await;
			}
			self.escalation.sent(signal, is_gone, self.clock);
		})
	}

	pub(super) fn step<'end>(
		&'end mut self,
		step: Step,
		task: &'end mut OpenTask<'_>,
	) -> LocalFuture<'end, ControlFlow<()>> {
		Box::pin(async move {
			match step {
				Step::LeaderSignal(signal, leader_side) => {
					if let Err(error) = leader_side.send(task.child(), signal) {
						tracing::debug!("cannot send {signal:?} to the leader: {error}");
					}
					self.escalation.sent(signal, false, self.clock);
				}
				Step::Signal(signal) => self.signal(signal, task.child()).await,
				Step::StopReading => {
					let reading_end = stopped_reading(task.has_ended());
					tracing::debug!("{reading_end}");
					return ControlFlow::Break(());
				}
			}
			ControlFlow::Continue(())
		})
	}

	pub(super) fn stop(&mut self, stop: RunStop, child: &mut dyn Child) {
		if !child.has_exited() {
			self.stop_for(stop, false);
		}
	}

	pub(super) fn stop_for(&mut self, stop: RunStop, exited: bool) {
		let reason = stop.reason();
		tracing::debug!("{reason}");
		self.stop = Some(stop);
		if !exited && self.escalation.running() {
			self.escalation.terminate();
		}
	}
}
