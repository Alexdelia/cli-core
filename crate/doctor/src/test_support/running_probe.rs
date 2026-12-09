use app::Environment;
use proc::{LocalFuture, Program, Session};
use ui::{Label, TaskOutcome, label, prose};

use crate::{Probe, Status};

pub(crate) const TOOL: &str = "tool";

#[derive(Debug)]
pub(crate) struct RunningProbe;

impl Probe for RunningProbe {
	fn label(&self) -> Label {
		label!("tool-check")
	}

	fn status<'session>(
		&'session self,
		session: &'session Session<'_>,
		_: &'session Environment,
	) -> LocalFuture<'session, Status> {
		Box::pin(async move {
			let ran = session
				.run(label!("tool"), None, Program::new(TOOL, "/"))
				.await;
			if ran.is_ok_and(|finished| finished.outcome == TaskOutcome::Passed) {
				Status::Ok
			} else {
				Status::Missing {
					help: prose!("repair the tool"),
					prose: prose!("tool failed"),
				}
			}
		})
	}
}
