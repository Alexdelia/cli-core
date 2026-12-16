use futures::future::LocalBoxFuture;
use pipeline::StopSignal;

use crate::scheduler::completion::finalize;
use crate::scheduler::dispatch::{
	dispatch, handle_acquire, handle_readiness, handle_running, start_job,
};
use crate::scheduler::failure::{handle_stalled, handle_stop};
use crate::scheduler::job_state::{JobPhase, JobRuntime};
use crate::scheduler::runner::message::{SchedulerMessage, next_message};
use crate::scheduler::runner::scheduler::Scheduler;
use crate::{JobId, JobSpec, RunReport};

pub(crate) fn run_loop<'scheduler>(
	scheduler: &'scheduler mut Scheduler<'_>,
	root: JobSpec,
	stop: StopSignal,
) -> LocalBoxFuture<'scheduler, RunReport> {
	Box::pin(async move {
		let root_id = root.id().clone();
		drop(
			scheduler
				.job_map
				.insert(root_id.clone(), JobRuntime::new(root, None)),
		);
		start_job(scheduler, &root_id);
		dispatch(scheduler);
		if stop.is_stopped() {
			handle_stop(scheduler);
			dispatch(scheduler);
		}
		while !is_root_completed(scheduler, &root_id) {
			let observe_stop = if scheduler.stop_observed {
				None
			} else {
				Some(&stop)
			};
			let scheduler_message = next_message(
				&mut scheduler.acquire_map,
				&mut scheduler.readiness_map,
				&mut scheduler.running_map,
				observe_stop,
			)
			.await;
			apply_message(scheduler, scheduler_message, &stop);
			dispatch(scheduler);
		}
		finalize(scheduler)
	})
}

fn apply_message(scheduler: &mut Scheduler<'_>, message: SchedulerMessage, stop: &StopSignal) {
	match message {
		SchedulerMessage::Acquire(acquire_message) => handle_acquire(scheduler, acquire_message),
		SchedulerMessage::Readiness(readiness_message) => {
			handle_readiness(scheduler, readiness_message);
		}
		SchedulerMessage::Running(running_message) => {
			handle_running(scheduler, &running_message.key, running_message.outcome);
		}
		SchedulerMessage::Stalled => {
			if stop.is_stopped() && !scheduler.stop_observed {
				handle_stop(scheduler);
			} else {
				handle_stalled(scheduler);
			}
		}
		SchedulerMessage::Stop => handle_stop(scheduler),
	}
	if stop.is_stopped() && !scheduler.stop_observed {
		handle_stop(scheduler);
	}
}

fn is_root_completed(scheduler: &Scheduler<'_>, root_id: &JobId) -> bool {
	scheduler
		.job_map
		.get(root_id)
		.is_some_and(|job| job.phase == JobPhase::Completed)
}
