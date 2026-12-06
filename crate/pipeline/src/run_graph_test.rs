use std::collections::BTreeMap;
use std::time::Duration;

use futures::FutureExt as _;
use futures::future::LocalBoxFuture;

use crate::test_support::{
	FailingBudget, FakeJob, REFUSED_WEIGHT, Script, SemaphoreBudget, id, spec, weighted_spec,
};
use crate::{
	Budget, Estimate, FINISH_WITHIN, FailPolicy, Graph, NotRunReason, TaskEnd, TaskId, TaskSpec,
	run_graph,
};

const FAST: FailPolicy = FailPolicy::Fast {
	finish_within: FINISH_WITHIN,
};

fn secs(second: u64) -> Duration {
	Duration::from_secs(second)
}

fn run_with<'this>(
	spec_list: Vec<TaskSpec>,
	job: &'this FakeJob,
	budget: &'this dyn Budget,
	policy: FailPolicy,
) -> LocalBoxFuture<'this, BTreeMap<TaskId, TaskEnd>> {
	Box::pin(async move {
		let graph = Graph::new(spec_list).unwrap();
		run_graph(&graph, job, budget, job.clock(), policy).await
	})
}

fn run(
	spec_list: Vec<TaskSpec>,
	job: &FakeJob,
	policy: FailPolicy,
) -> LocalBoxFuture<'_, BTreeMap<TaskId, TaskEnd>> {
	Box::pin(async move {
		let budget = SemaphoreBudget::new(100);
		run_with(spec_list, job, &budget, policy).await
	})
}

fn end_of(end_map: &BTreeMap<TaskId, TaskEnd>, name: &str) -> TaskEnd {
	end_map[&id(name)].clone()
}

fn not_run(reason: NotRunReason) -> TaskEnd {
	TaskEnd::NotRun(reason)
}

#[tokio::test(start_paused = true)]
async fn ready_tasks_start_together() {
	let job = FakeJob::new(&[
		("a", Script::passes(5)),
		("b", Script::passes(5)),
		("c", Script::passes(5)),
	]);
	let end_map = run(
		vec![spec("a", &[]), spec("b", &[]), spec("c", &[])],
		&job,
		FAST,
	)
	.await;
	assert_eq!(job.started_at("a"), Some(secs(0)));
	assert_eq!(job.started_at("b"), Some(secs(0)));
	assert_eq!(job.started_at("c"), Some(secs(0)));
	assert!(end_map.values().all(|end| *end == TaskEnd::Passed));
}

#[tokio::test(start_paused = true)]
async fn need_waits_for_need() {
	let job = FakeJob::new(&[("a", Script::passes(5)), ("b", Script::passes(2))]);
	let end_map = run(vec![spec("a", &[]), spec("b", &["a"])], &job, FAST).await;
	assert_eq!(job.started_at("b"), Some(secs(5)));
	assert_eq!(end_of(&end_map, "b"), TaskEnd::Passed);
}

#[tokio::test(start_paused = true)]
async fn no_tier_barrier() {
	let job = FakeJob::new(&[
		("lint_a", Script::passes(5)),
		("lint_b", Script::passes(8)),
		("test", Script::passes(20)),
		("after_lint_a", Script::passes(1)),
	]);
	let spec_list = vec![
		spec("lint_a", &[]),
		spec("lint_b", &[]),
		spec("test", &[]),
		spec("after_lint_a", &["lint_a"]),
	];
	drop(run(spec_list, &job, FAST).await);
	assert_eq!(job.started_at("test"), Some(secs(0)));
	assert_eq!(job.started_at("after_lint_a"), Some(secs(5)));
}

#[tokio::test(start_paused = true)]
async fn failed_need_marks_dependent_not_run() {
	let job = FakeJob::new(&[("a", Script::fails(1))]);
	let spec_list = vec![spec("a", &[]), spec("b", &["a"]), spec("c", &["b"])];
	let end_map = run(spec_list, &job, FailPolicy::KeepGoing).await;
	assert_eq!(end_of(&end_map, "a"), TaskEnd::Failed);
	assert_eq!(
		end_of(&end_map, "b"),
		not_run(NotRunReason::NeedFailed(id("a")))
	);
	assert_eq!(
		end_of(&end_map, "c"),
		not_run(NotRunReason::NeedFailed(id("a")))
	);
	assert_eq!(job.started_at("b"), None);
}

#[tokio::test(start_paused = true)]
async fn keep_going_runs_independent_after_failure() {
	let job = FakeJob::new(&[
		("a", Script::fails(1)),
		("slow", Script::passes(30)),
		("early", Script::passes(2)),
		("late", Script::passes(2)),
	]);
	let spec_list = vec![
		spec("a", &[]),
		spec("slow", &[]),
		spec("early", &[]),
		spec("late", &["early"]),
	];
	let end_map = run(spec_list, &job, FailPolicy::KeepGoing).await;
	assert_eq!(end_of(&end_map, "slow"), TaskEnd::Passed);
	assert_eq!(end_of(&end_map, "late"), TaskEnd::Passed);
	assert_eq!(job.started_at("late"), Some(secs(2)));
}

#[tokio::test(start_paused = true)]
async fn fail_fast_starts_nothing_new() {
	let job = FakeJob::new(&[
		("fails", Script::fails(1)),
		("short", Script::passes(3).estimated(Estimate::Short)),
	]);
	let spec_list = vec![
		spec("fails", &[]),
		spec("short", &[]),
		spec("after_short", &["short"]),
		spec("after_after", &["after_short"]),
	];
	let end_map = run(spec_list, &job, FAST).await;
	assert_eq!(end_of(&end_map, "short"), TaskEnd::Passed);
	assert_eq!(
		end_of(&end_map, "after_short"),
		not_run(NotRunReason::FailFast)
	);
	assert_eq!(
		end_of(&end_map, "after_after"),
		not_run(NotRunReason::FailFast)
	);
	assert_eq!(job.started_at("after_short"), None);
}

#[tokio::test(start_paused = true)]
async fn fail_fast_stops_long_running() {
	let job = FakeJob::new(&[
		("fails", Script::fails(1)),
		("unknown", Script::passes(30)),
		(
			"beyond",
			Script::passes(30).estimated(Estimate::Remaining(Duration::from_secs(11))),
		),
	]);
	let spec_list = vec![
		spec("fails", &[]),
		spec("unknown", &[]),
		spec("beyond", &[]),
		spec("after_unknown", &["unknown"]),
	];
	let end_map = run(spec_list, &job, FAST).await;
	assert_eq!(end_of(&end_map, "unknown"), TaskEnd::Stopped);
	assert_eq!(end_of(&end_map, "beyond"), TaskEnd::Stopped);
	assert_eq!(
		end_of(&end_map, "after_unknown"),
		not_run(NotRunReason::NeedFailed(id("unknown")))
	);
	assert_eq!(job.estimate_elapsed("unknown"), [Duration::from_secs(1)]);
}

#[tokio::test(start_paused = true)]
async fn fail_fast_lets_short_finish() {
	let job = FakeJob::new(&[
		("fails", Script::fails(1)),
		("short", Script::passes(3).estimated(Estimate::Short)),
		(
			"within",
			Script::passes(9).estimated(Estimate::Remaining(Duration::from_secs(10))),
		),
		("followed", Script::passes(30).followed()),
	]);
	let spec_list = vec![
		spec("fails", &[]),
		spec("short", &[]),
		spec("within", &[]),
		spec("followed", &[]),
	];
	let end_map = run(spec_list, &job, FAST).await;
	assert_eq!(end_of(&end_map, "short"), TaskEnd::Passed);
	assert_eq!(end_of(&end_map, "within"), TaskEnd::Passed);
	assert_eq!(end_of(&end_map, "followed"), TaskEnd::Passed);
}

#[tokio::test(start_paused = true)]
async fn kept_task_is_not_evaluated_again() {
	let job = FakeJob::new(&[
		("first", Script::fails(1)),
		("second", Script::fails(2).estimated(Estimate::Short)),
		("kept", Script::passes(5).estimated(Estimate::Short)),
	]);
	let spec_list = vec![spec("first", &[]), spec("second", &[]), spec("kept", &[])];
	let end_map = run(spec_list, &job, FAST).await;
	assert_eq!(end_of(&end_map, "second"), TaskEnd::Failed);
	assert_eq!(job.estimate_elapsed("kept").len(), 1);
}

#[tokio::test(start_paused = true)]
async fn fail_fast_drops_task_waiting_for_budget() {
	let job = FakeJob::new(&[("fails", Script::fails(1)), ("waits", Script::passes(1))]);
	let spec_list = vec![spec("fails", &[]), spec("waits", &[])];
	let budget = SemaphoreBudget::new(1);
	let end_map = run_with(spec_list, &job, &budget, FAST).await;
	assert_eq!(end_of(&end_map, "waits"), not_run(NotRunReason::FailFast));
	assert_eq!(job.started_at("waits"), None);
}

#[tokio::test(start_paused = true)]
async fn budget_weight_delays_start() {
	let job = FakeJob::new(&[("a", Script::passes(4)), ("b", Script::passes(1))]);
	let spec_list = vec![weighted_spec("a", &[], 2), weighted_spec("b", &[], 2)];
	let budget = SemaphoreBudget::new(2);
	drop(run_with(spec_list, &job, &budget, FAST).await);
	assert_eq!(job.started_at("b"), Some(secs(4)));
}

#[tokio::test(start_paused = true)]
async fn budget_error_is_reported_and_fails_fast() {
	let job = FakeJob::new(&[("first", Script::passes(1)), ("long", Script::passes(30))]);
	let spec_list = vec![
		spec("first", &[]),
		spec("long", &[]),
		weighted_spec("heavy", &["first"], REFUSED_WEIGHT),
		spec("after_heavy", &["heavy"]),
	];
	let end_map = run_with(spec_list, &job, &FailingBudget, FAST).await;
	let refused = not_run(NotRunReason::Budget("budget refused".to_owned()));
	assert_eq!(end_of(&end_map, "heavy"), refused);
	assert_eq!(end_of(&end_map, "after_heavy"), refused);
	assert_eq!(end_of(&end_map, "long"), TaskEnd::Stopped);
	assert_eq!(job.started_at("heavy"), None);
}

#[tokio::test(start_paused = true)]
async fn dropped_run_releases_grant() {
	let job = FakeJob::new(&[("a", Script::passes(5))]);
	let budget = SemaphoreBudget::new(2);
	let graph = Graph::new(vec![weighted_spec("a", &[], 2)]).unwrap();
	let mut run = run_graph(&graph, &job, &budget, job.clock(), FAST);
	assert!((&mut run).now_or_never().is_none());
	assert_eq!(budget.available(), 0);
	drop(run);
	assert_eq!(budget.available(), 2);
}

#[tokio::test(start_paused = true)]
async fn empty_graph_runs_nothing() {
	let job = FakeJob::new(&[]);
	assert!(run(vec![], &job, FAST).await.is_empty());
}

#[tokio::test(start_paused = true)]
async fn elastic_task_takes_every_free_slot_and_is_told_how_many() {
	let job = FakeJob::new(&[("a", Script::passes(1).elastic())]);
	let budget = SemaphoreBudget::new(10);
	drop(run_with(vec![weighted_spec("a", &[], 4)], &job, &budget, FAST).await);
	assert_eq!(job.held_by("a"), Some(10));
}

#[tokio::test(start_paused = true)]
async fn fixed_task_is_told_its_weight() {
	let job = FakeJob::new(&[("a", Script::passes(1))]);
	let budget = SemaphoreBudget::new(10);
	drop(run_with(vec![weighted_spec("a", &[], 3)], &job, &budget, FAST).await);
	assert_eq!(job.held_by("a"), Some(3));
}

#[tokio::test(start_paused = true)]
async fn elastic_task_on_a_budget_without_elasticity_is_a_fixed_acquire() {
	let job = FakeJob::new(&[("a", Script::passes(1).elastic())]);
	let end_map = run_with(
		vec![weighted_spec("a", &[], REFUSED_WEIGHT)],
		&job,
		&FailingBudget,
		FAST,
	)
	.await;
	assert_eq!(
		end_of(&end_map, "a"),
		not_run(NotRunReason::Budget("budget refused".to_owned()))
	);
}

#[tokio::test(start_paused = true)]
async fn elastic_tasks_ready_together_share_the_slots() {
	let job = FakeJob::new(&[
		("a", Script::passes(1).elastic()),
		("b", Script::passes(1).elastic()),
		("c", Script::passes(1).elastic()),
	]);
	let budget = SemaphoreBudget::new(12);
	drop(
		run_with(
			vec![
				weighted_spec("a", &[], 2),
				weighted_spec("b", &[], 2),
				weighted_spec("c", &[], 2),
			],
			&job,
			&budget,
			FAST,
		)
		.await,
	);
	let mut held_list: Vec<u32> = ["a", "b", "c"]
		.iter()
		.map(|name| job.held_by(name).unwrap())
		.collect();
	held_list.sort_unstable();
	assert_eq!(held_list, [2, 4, 6]);
}

#[tokio::test(start_paused = true)]
async fn elastic_task_whose_work_is_cached_takes_no_slot() {
	let job = FakeJob::new(&[("a", Script::passes(1).elastic().cached())]);
	let budget = SemaphoreBudget::new(10);
	drop(run_with(vec![weighted_spec("a", &[], 4)], &job, &budget, FAST).await);
	assert_eq!(job.held_by("a"), Some(0));
	assert_eq!(budget.available(), 10);
}

#[tokio::test(start_paused = true)]
async fn lone_elastic_miss_among_cached_tasks_takes_every_free_slot() {
	let job = FakeJob::new(&[
		("a", Script::passes(1).elastic()),
		("b", Script::passes(1).elastic().cached()),
		("c", Script::passes(1).elastic().cached()),
	]);
	let budget = SemaphoreBudget::new(12);
	drop(
		run_with(
			vec![
				weighted_spec("a", &[], 4),
				weighted_spec("b", &[], 4),
				weighted_spec("c", &[], 4),
			],
			&job,
			&budget,
			FAST,
		)
		.await,
	);
	assert_eq!(
		[job.held_by("a"), job.held_by("b"), job.held_by("c")],
		[Some(12), Some(0), Some(0)]
	);
}

#[tokio::test(start_paused = true)]
async fn elastic_misses_share_the_slots_and_cached_tasks_do_not_count() {
	let job = FakeJob::new(&[
		("a", Script::passes(1).elastic()),
		("b", Script::passes(1).elastic()),
		("c", Script::passes(1).elastic().cached()),
	]);
	let budget = SemaphoreBudget::new(12);
	drop(
		run_with(
			vec![
				weighted_spec("a", &[], 2),
				weighted_spec("b", &[], 2),
				weighted_spec("c", &[], 2),
			],
			&job,
			&budget,
			FAST,
		)
		.await,
	);
	assert_eq!(
		[job.held_by("a"), job.held_by("b"), job.held_by("c")],
		[Some(6), Some(6), Some(0)]
	);
}

#[tokio::test(start_paused = true)]
async fn no_grant_is_made_before_the_slowest_probe_of_the_wave_answers() {
	let job = FakeJob::new(&[
		("a", Script::passes(1).elastic()),
		("b", Script::passes(1).elastic().probing(2)),
	]);
	let budget = SemaphoreBudget::new(12);
	drop(
		run_with(
			vec![weighted_spec("a", &[], 2), weighted_spec("b", &[], 2)],
			&job,
			&budget,
			FAST,
		)
		.await,
	);
	assert_eq!([job.held_by("a"), job.held_by("b")], [Some(6), Some(6)]);
}
