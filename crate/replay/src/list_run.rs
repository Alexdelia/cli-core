use std::io;
use std::path::Path;

use app::{Context, Exit};
use ui::run_dir::{ResolveError, RunFilter, RunSummary, log_root, run_list};
use ui::{Label, OutputOption, mode, render_run_list};

use crate::render_exit::render_exit;
use crate::scope_search::scope_search;
use crate::{LookupError, RunChoice, RunSelector};

#[must_use]
pub fn list_run(selector: &RunSelector, option: OutputOption, context: Context<'_>) -> Exit {
	let stdio = context.stdio;
	let env = context.env;
	let mode = mode(&option, stdio.terminal(), &env.ui, context.theme);
	let process = match listed_process(selector) {
		Ok(process) => process,
		Err(error) => return error.fail(stdio, mode),
	};
	let search = match scope_search(stdio, mode, env, context.run_setting, selector.any_scope) {
		Ok(search) => search,
		Err(exit) => return exit,
	};
	let root = log_root(env.app.name, env.tmpdir.as_deref(), env.uid);
	let filter = RunFilter {
		process,
		scope: search.filter(),
	};
	match run_list(&root, &filter, selector.limit).or_else(|error| no_run_is_empty(&root, &error)) {
		Ok(list) => render_exit(render_run_list(stdio, mode, &list), stdio, mode),
		Err(error) => LookupError::Resolve(error).fail(stdio, mode),
	}
}

fn listed_process(selector: &RunSelector) -> Result<Option<Label>, LookupError> {
	match selector.run.clone() {
		Some(RunChoice::Run(run)) => Err(LookupError::RunWithList { run }),
		Some(RunChoice::Process(process)) => Ok(Some(process)),
		None => Ok(None),
	}
}

pub(crate) fn no_run_is_empty(
	root: &Path,
	error: &io::Error,
) -> Result<Vec<RunSummary>, ResolveError> {
	if error.kind() == io::ErrorKind::NotFound {
		Ok(Vec::new())
	} else {
		Err(ResolveError::Io {
			kind: error.kind(),
			root: root.to_path_buf(),
		})
	}
}
