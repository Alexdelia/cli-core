use std::pin::Pin;
use std::time::Duration;

use clock::Clock;
use tokio_util::sync::{CancellationToken, WaitForCancellationFutureOwned};

use super::kill::kill;
use super::stage::{Phase, Stage};
use super::{SoftStop, Step, TokenTree};
use crate::runner::Signal;

const GRACE: Duration = Duration::from_secs(5);
const DRAIN: Duration = Duration::from_millis(100);

type Cancelled = Pin<Box<WaitForCancellationFutureOwned>>;

pub(crate) struct Escalation<'tree> {
	active: CancellationToken,
	cancelled: bool,
	grace: Duration,
	kill: Cancelled,
	killed: bool,
	soft: Cancelled,
	soft_stop: SoftStop,
	stage: Stage,
	terminated: bool,
	tree: &'tree TokenTree,
}

impl<'tree> Escalation<'tree> {
	pub(crate) fn cancelled(&self) -> bool {
		self.cancelled || (self.terminated && self.active.is_cancelled())
	}

	pub(crate) fn child_exited(&mut self) {
		if self.stage.phase() == Phase::Running {
			self.stage = Stage::at(Phase::Exited);
		}
	}

	pub(crate) async fn due(&mut self) -> Step {
		let tree = self.tree;
		let phase = self.stage.phase();
		let reading_only = matches!(phase, Phase::GroupGone | Phase::Draining);
		let kill_armed = match phase {
			Phase::Exited | Phase::Terminating => false,
			Phase::GroupGone | Phase::Draining => !self.killed,
			Phase::Running | Phase::Graced => true,
		};
		let soft_armed = phase == Phase::Running;
		let (step, cancelled, killed) = tokio::select! {
			biased;
			() = self.kill.as_mut(), if kill_armed => on_kill(reading_only),
			() = self.soft.as_mut(), if soft_armed => (self.soft_stop.step(tree), true, false),
			step = self.stage.due() => (step, false, false),
		};
		self.cancelled |= cancelled;
		self.killed |= killed;
		step
	}

	pub(crate) fn graced(&self) -> bool {
		self.stage.phase() == Phase::Graced
	}

	pub(crate) fn new(tree: &'tree TokenTree) -> Self {
		Self {
			active: tree.active().clone(),
			cancelled: false,
			grace: GRACE,
			kill: Box::pin(tree.kill().clone().cancelled_owned()),
			killed: false,
			soft: Box::pin(tree.active().clone().cancelled_owned()),
			soft_stop: SoftStop::default(),
			stage: Stage::default(),
			terminated: false,
			tree,
		}
	}

	pub(crate) fn running(&self) -> bool {
		self.stage.phase() == Phase::Running
	}

	pub(crate) fn sent(&mut self, signal: Signal, group_gone: bool, clock: &dyn Clock) {
		self.stage = match (signal, group_gone) {
			(Signal::Kill, _) => Stage::sleeping(Phase::Draining, clock.sleep(DRAIN)),
			(_, false) => Stage::sleeping(Phase::Graced, clock.sleep(self.grace)),
			(_, true) => Stage::sleeping(
				Phase::GroupGone,
				clock.sleep(self.grace.saturating_add(DRAIN)),
			),
		};
	}

	pub(crate) fn still_stopping(&mut self) {
		if self.stage.phase() == Phase::GroupGone {
			self.stage.enter(Phase::Graced);
		}
	}

	pub(crate) const fn stopping_softly(mut self, soft_stop: SoftStop) -> Self {
		self.soft_stop = soft_stop;
		self
	}

	pub(crate) fn terminate(&mut self) {
		self.stage = Stage::at(Phase::Terminating);
		self.terminated = true;
	}

	pub(crate) fn waiting(mut self, grace: Option<Duration>) -> Self {
		self.grace = grace.unwrap_or(GRACE);
		self
	}
}

fn on_kill(reading_only: bool) -> (Step, bool, bool) {
	if reading_only {
		(Step::StopReading, false, true)
	} else {
		(kill("second interrupt"), true, true)
	}
}
