use app::AppId;
use clap::{Arg, Command};
use replay::{ANY_SCOPE_ARG_ID, RUN_ARG_ID};
use ui::run_dir::RunScopeName;

pub(crate) fn run_view(view: Command, app: AppId) -> Command {
	let scoped = mut_present_arg(view, ANY_SCOPE_ARG_ID, |any_scope| match app.scope {
		Some(scope) => named_any_flag(any_scope, scope),
		None => any_scope.hide(true),
	});
	mut_present_arg(scoped, RUN_ARG_ID, |run| with_run_candidate(run, app))
}

fn mut_present_arg(command: Command, id: &str, mutate: impl FnOnce(Arg) -> Arg) -> Command {
	if command
		.get_arguments()
		.any(|argument| argument.get_id() == id)
	{
		command.mut_arg(id, mutate)
	} else {
		command
	}
}

fn named_any_flag(any_scope: Arg, scope: RunScopeName) -> Arg {
	any_scope
		.long(scope.any_flag.trim_start_matches('-'))
		.help(format!("include runs of every {}", scope.noun))
}

#[cfg(feature = "shell")]
fn with_run_candidate(run: Arg, app: AppId) -> Arg {
	run.add(completion::run_or_process_candidate(app))
}

#[cfg(not(feature = "shell"))]
const fn with_run_candidate(run: Arg, _app: AppId) -> Arg {
	run
}
