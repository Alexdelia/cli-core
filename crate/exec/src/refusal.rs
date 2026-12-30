use app::{Exit, Refusal};
use proc::{End, Program, SpawnError, spawn_refusal_help, spawn_refusal_prose};
use ui::resource::child_tail;
use ui::{Notice, prose};

use crate::bare_run::BareEnd;

#[must_use]
pub fn failed_run(program: &Program, end: &BareEnd) -> Refusal {
	let help = (!end.stderr_tail.is_empty()).then(|| prose!("{}", child_tail(&end.stderr_tail)));
	Refusal::new(
		Notice {
			help,
			prose: prose!("{} failed", program.command()),
		},
		Exit::from(End::Exited(end.exit)),
	)
}

#[must_use]
pub fn spawn_refused(program: &Program, error: &SpawnError) -> Refusal {
	Refusal::new(
		Notice {
			help: spawn_refusal_help(error),
			prose: spawn_refusal_prose(&program.invocation().argv, error),
		},
		Exit::from(End::SpawnFailed(error.kind)),
	)
}
