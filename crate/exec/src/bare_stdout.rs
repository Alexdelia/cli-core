use app::Refusal;
use clock::Clock;
use proc::{LocalFuture, Program, Runner};

use crate::bare_run::bare_run;
use crate::refusal::{failed_run, spawn_refused};

pub fn bare_stdout<'run>(
	runner: &'run dyn Runner,
	program: &'run Program,
	clock: &'run dyn Clock,
) -> LocalFuture<'run, Result<String, Refusal>> {
	Box::pin(async move {
		let end = bare_run(runner, program, clock)
			.await
			.map_err(|error| spawn_refused(program, &error))?;
		if end.passed() {
			Ok(end.stdout)
		} else {
			Err(failed_run(program, &end))
		}
	})
}
