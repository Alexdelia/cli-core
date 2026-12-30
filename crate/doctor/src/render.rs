use app::{Environment, Exit};
use proc::{LocalFuture, Session, TaskHandle};
use ui::TaskOutcome;

use crate::{Probe, Status};

pub fn render<'session>(
	probe_list: &'session [&'session dyn Probe],
	session: &'session Session<'_>,
	env: &'session Environment,
) -> LocalFuture<'session, Exit> {
	Box::pin(async move {
		let mut exit_list = Vec::with_capacity(probe_list.len());
		for probe in probe_list {
			exit_list.push(check(*probe, session, env).await);
		}
		first_failure(exit_list)
	})
}

pub fn first_failure<L>(exit_list: L) -> Exit
where
	L: IntoIterator<Item = Exit>,
{
	exit_list
		.into_iter()
		.find(|exit| *exit != Exit::Ok)
		.unwrap_or(Exit::Ok)
}

fn check<'session>(
	probe: &'session dyn Probe,
	session: &'session Session<'_>,
	env: &'session Environment,
) -> LocalFuture<'session, Exit> {
	Box::pin(async move {
		let opened = session.task(probe.label(), probe.command());
		let status = probe.status(session, env).await;
		opened.map_or(Exit::IoError, |task| conclude(task, status, session))
	})
}

pub fn conclude(task: TaskHandle<'_>, status: Status, session: &Session<'_>) -> Exit {
	match status {
		Status::Known(fact) => {
			let _id = task.finish_known(fact);
			Exit::Ok
		}
		Status::Missing { help, prose } => {
			session.error_with_help(Some(task.finish(TaskOutcome::Failed)), prose, help);
			Exit::Unavailable
		}
		Status::Ok => {
			let _id = task.finish(TaskOutcome::Passed);
			Exit::Ok
		}
		Status::Skipped(reason) => {
			session.warn(Some(task.finish(TaskOutcome::Skipped)), reason);
			Exit::Ok
		}
		Status::Warned { help, prose } => {
			session.warn_with_help(Some(task.finish(TaskOutcome::Passed)), prose, help);
			Exit::Ok
		}
	}
}
