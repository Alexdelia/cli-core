use app::AppId;
use clap::{Arg, Command};
use ui::run_dir::RunScopeName;

const RUN_VIEW_LIST: [&str; 2] = ["replay", "report"];
const RUN_ID: &str = "run";
const ANY_SCOPE_ID: &str = "any_scope";

#[must_use]
pub fn augment(command: Command, app: AppId) -> Command {
	RUN_VIEW_LIST.into_iter().fold(command, |augmented, view| {
		if augmented.find_subcommand(view).is_some() {
			augmented.mut_subcommand(view, |subcommand| run_view(subcommand, app))
		} else {
			augmented
		}
	})
}

fn run_view(view: Command, app: AppId) -> Command {
	let scoped = mut_present_arg(view, ANY_SCOPE_ID, |any_scope| match app.scope {
		Some(scope) => named_any_flag(any_scope, scope),
		None => any_scope.hide(true),
	});
	mut_present_arg(scoped, RUN_ID, |run| with_run_candidate(run, app))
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
