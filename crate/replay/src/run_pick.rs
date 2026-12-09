use std::io;
use std::path::Path;

use app::{Environment, Exit, RunSettingSource};
use signal::{SignalWatch, interruptible_pick};
use ui::resource::pick as pick_row;
use ui::run_dir::{ResolveError, RunFilter, RunSummary, log_root, run_list};
use ui::{Mode, Stdio};

use crate::no_run_is_empty::no_run_is_empty;
use crate::scope_search::{ScopeSearch, scope_search};
use crate::{LookupError, ResolvedRun};

pub(crate) fn picked_run(
	stdio: &mut Stdio,
	mode: Mode,
	env: &Environment,
	run_setting: &dyn RunSettingSource,
	any_scope: bool,
	watch: &SignalWatch<'_>,
) -> Result<Option<ResolvedRun>, Exit> {
	let log_root = log_root(env.app.name, env.tmpdir.as_deref(), env.uid);
	let search = scope_search(stdio, mode, env, run_setting, any_scope)?;
	let summary_list = offered(&log_root, &search).map_err(|error| error.fail(stdio, mode))?;
	let item_list: Vec<_> = summary_list.iter().map(pick_row::run).collect();
	let picked = interruptible_pick(watch, stdio, mode, &item_list)?
		.map_err(|error| LookupError::Picker(io::Error::from(error).kind()).fail(stdio, mode))?;
	Ok(picked
		.and_then(|index| summary_list.into_iter().nth(index))
		.map(|summary| ResolvedRun {
			dir: log_root.join(summary.name),
			log_root,
		}))
}

fn offered(log_root: &Path, search: &ScopeSearch) -> Result<Vec<RunSummary>, LookupError> {
	let filter = RunFilter {
		process: None,
		scope: search.filter(),
	};
	let summary_list = run_list(log_root, &filter, usize::MAX)
		.or_else(|error| no_run_is_empty(log_root, &error))
		.map_err(LookupError::Resolve)?;
	if summary_list.is_empty() {
		return Err(LookupError::Resolve(ResolveError::NoMatch {
			process: None,
			root: log_root.to_path_buf(),
			scope: filter.scope,
			scope_name: search.name(),
		}));
	}
	Ok(summary_list)
}
