use std::path::{Path, PathBuf};

use app::{Environment, Exit, RunSettingSource};
use ui::run_dir::{RunFilter, log_root, resolve, select};
use ui::{Label, Mode, Stdio};

use crate::scope_search::{ScopeSearch, scope_search};
use crate::{LookupError, RunChoice};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedRun {
	pub dir: PathBuf,
	pub log_root: PathBuf,
}

pub fn resolved_run(
	stdio: &mut Stdio,
	mode: Mode,
	env: &Environment,
	run_setting: &dyn RunSettingSource,
	choice: &RunChoice,
	any_scope: bool,
) -> Result<ResolvedRun, Exit> {
	let log_root = log_root(env.app.name, env.tmpdir.as_deref(), env.uid);
	let located = match choice.clone() {
		RunChoice::Run(name) => named(&log_root, &name, env, any_scope),
		RunChoice::Process(process) => {
			let search = scope_search(stdio, mode, env, run_setting, any_scope)?;
			selected(&log_root, process, &search)
		}
	};
	located
		.map(|dir| ResolvedRun { dir, log_root })
		.map_err(|error| error.fail(stdio, mode))
}

fn named(
	log_root: &Path,
	name: &str,
	env: &Environment,
	any_scope: bool,
) -> Result<PathBuf, LookupError> {
	match env.app.scope {
		Some(scope_name) if any_scope => Err(LookupError::RunWithAnyScope {
			run: name.to_owned(),
			scope_name,
		}),
		_ => resolve(log_root, Some(name)).map_err(LookupError::Resolve),
	}
}

fn selected(log_root: &Path, process: Label, search: &ScopeSearch) -> Result<PathBuf, LookupError> {
	let filter = RunFilter {
		process: Some(process),
		scope: search.filter(),
	};
	select(log_root, &filter, search.name()).map_err(LookupError::Resolve)
}
