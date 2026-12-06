use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::future::poll_fn;
use std::io;
use std::rc::Rc;
use std::task::{Context, Poll};
use std::time::Duration;

use clock::Clock;
use futures::StreamExt as _;
use futures::future::LocalBoxFuture;
use futures::stream::FuturesUnordered;

use crate::elastic_wave::{Granting, elastic_wave};
use crate::event::Event;
use crate::running_task::RunningTask;
use crate::unstarted_end::settle_unstarted;
use crate::{
	Budget, FailPolicy, Grant, Graph, Job, NotRunReason, StopSignal, TaskEnd, TaskId, TaskSpec,
	WorkEnd, keeps_running,
};

type Waiting<'this> = FuturesUnordered<Granting<'this>>;
type Running<'this> = FuturesUnordered<LocalBoxFuture<'this, (TaskId, WorkEnd)>>;

pub(crate) struct Scheduler<'this> {
	budget: &'this dyn Budget,
	clock: &'this dyn Clock,
	elastic_waiting: Rc<Cell<u32>>,
	end_map: BTreeMap<TaskId, TaskEnd>,
	failed_fast: bool,
	graph: &'this Graph,
	job: &'this dyn Job,
	launched: BTreeSet<TaskId>,
	policy: FailPolicy,
	running: Running<'this>,
	running_map: BTreeMap<TaskId, RunningTask>,
	waiting: Waiting<'this>,
}

impl<'this> Scheduler<'this> {
	fn budget_refused(&mut self, id: TaskId, error: &io::Error) {
		let reason = NotRunReason::Budget(error.to_string());
		drop(self.end_map.insert(id, TaskEnd::NotRun(reason)));
		self.first_failure();
	}

	fn ended(&mut self, id: TaskId, end: WorkEnd) {
		drop(self.running_map.remove(&id));
		drop(self.end_map.insert(id, task_end(end)));
		if end == WorkEnd::Failed {
			self.first_failure();
		}
	}

	fn first_failure(&mut self) {
		if let FailPolicy::Fast { finish_within } = self.policy
			&& !self.failed_fast
		{
			self.failed_fast = true;
			self.waiting = FuturesUnordered::new();
			self.stop_long_running(finish_within);
		}
	}

	pub(crate) fn handle(&mut self, event: Event) {
		match event {
			Event::Granted(id, Ok(grant)) => self.run_task(id, grant),
			Event::Granted(id, Err(error)) => self.budget_refused(id, &error),
			Event::Ended(id, end) => self.ended(id, end),
		}
	}

	pub(crate) fn into_end_map(mut self) -> BTreeMap<TaskId, TaskEnd> {
		settle_unstarted(self.graph, &mut self.end_map);
		self.end_map
	}

	fn launch_fixed(&self, spec: &TaskSpec) {
		let id = spec.id.clone();
		let weight = spec.weight;
		let budget = self.budget;
		self.waiting.push(Box::pin(async move {
			let grant = budget.acquire(weight).await;
			(id, grant)
		}));
	}

	fn needs_passed(&self, spec: &TaskSpec) -> bool {
		spec.need_list
			.iter()
			.all(|need| self.end_map.get(need) == Some(&TaskEnd::Passed))
	}

	pub(crate) fn new(
		graph: &'this Graph,
		job: &'this dyn Job,
		budget: &'this dyn Budget,
		clock: &'this dyn Clock,
		policy: FailPolicy,
	) -> Self {
		Self {
			budget,
			clock,
			elastic_waiting: Rc::new(Cell::new(0)),
			end_map: BTreeMap::new(),
			failed_fast: false,
			graph,
			job,
			launched: BTreeSet::new(),
			policy,
			running: FuturesUnordered::new(),
			running_map: BTreeMap::new(),
			waiting: FuturesUnordered::new(),
		}
	}

	pub(crate) fn next_event(&mut self) -> LocalBoxFuture<'_, Option<Event>> {
		Box::pin(poll_fn(|cx| self.poll_event(cx)))
	}

	fn poll_event(&mut self, cx: &mut Context<'_>) -> Poll<Option<Event>> {
		let granted = self.waiting.poll_next_unpin(cx);
		if let Poll::Ready(Some((id, grant))) = granted {
			return Poll::Ready(Some(Event::Granted(id, grant)));
		}
		let ended = self.running.poll_next_unpin(cx);
		if let Poll::Ready(Some((id, end))) = ended {
			return Poll::Ready(Some(Event::Ended(id, end)));
		}
		if granted.is_ready() && ended.is_ready() {
			Poll::Ready(None)
		} else {
			Poll::Pending
		}
	}

	fn run_task(&mut self, id: TaskId, grant: Grant) {
		let (switch, stop) = StopSignal::pair();
		let started_at = self.clock.elapsed();
		drop(
			self.running_map
				.insert(id.clone(), RunningTask { started_at, switch }),
		);
		let job = self.job;
		let held = grant.held();
		self.running.push(Box::pin(async move {
			let end = job.run(&id, stop, held).await;
			drop(grant);
			(id, end)
		}));
	}

	pub(crate) fn start_ready(&mut self) {
		if self.failed_fast {
			return;
		}
		let graph = self.graph;
		let ready_list: Vec<&TaskSpec> = graph
			.spec_list()
			.iter()
			.filter(|spec| !self.launched.contains(&spec.id) && self.needs_passed(spec))
			.collect();
		self.launched
			.extend(ready_list.iter().map(|spec| spec.id.clone()));
		let (elastic_list, fixed_list): (Vec<&TaskSpec>, Vec<&TaskSpec>) = ready_list
			.into_iter()
			.partition(|spec| self.job.is_elastic(&spec.id));
		for spec in fixed_list {
			self.launch_fixed(spec);
		}
		if !elastic_list.is_empty() {
			let wave = elastic_wave(
				(self.job, self.budget),
				&self.elastic_waiting,
				&elastic_list,
			);
			self.waiting.extend(wave);
		}
	}

	fn stop_long_running(&self, finish_within: Duration) {
		for (id, task) in &self.running_map {
			let elapsed = self.clock.elapsed().saturating_sub(task.started_at);
			let estimate = self.job.estimate(id, elapsed);
			if !keeps_running(estimate, finish_within, self.job.is_followed(id)) {
				task.switch.stop();
			}
		}
	}
}

const fn task_end(end: WorkEnd) -> TaskEnd {
	match end {
		WorkEnd::Failed => TaskEnd::Failed,
		WorkEnd::Passed => TaskEnd::Passed,
		WorkEnd::Stopped => TaskEnd::Stopped,
	}
}
