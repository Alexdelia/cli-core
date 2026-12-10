use std::io;
use std::path::Path;

use app::{Exit, fail_with_help};
use ui::resource::io_error;
use ui::run_dir::{ResolveError, RunScopeName};
use ui::{Mode, Notice, Prose, Stdio, prose, resource};

const LIST_FLAG: &str = "--list";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LookupError {
	Picker(io::ErrorKind),
	Resolve(ResolveError),
	RunWithAnyScope {
		run: String,
		scope_name: RunScopeName,
	},
	RunWithList {
		run: String,
	},
}

impl LookupError {
	pub fn fail(&self, stdio: &mut Stdio, mode: Mode) -> Exit {
		fail_with_help(stdio, mode, &self.notice(), Exit::from(self))
	}

	#[must_use]
	pub fn help(&self) -> Option<Prose> {
		match self.clone() {
			Self::Resolve(resolve_error) => resolve_error.help(),
			Self::Picker(_kind) => None,
			Self::RunWithAnyScope {
				run: _run,
				scope_name: _scope_name,
			} => None,
			Self::RunWithList { run: _run } => None,
		}
	}

	#[must_use]
	pub fn notice(&self) -> Notice {
		Notice {
			help: self.help(),
			prose: self.prose(),
		}
	}

	#[must_use]
	pub fn prose(&self) -> Prose {
		match self.clone() {
			Self::Picker(kind) => {
				prose!("the picker stopped: {}", io_error(&io::Error::from(kind)))
			}
			Self::Resolve(resolve_error) => resolve_error.prose(),
			Self::RunWithAnyScope { run, scope_name } => takes_a_tool(scope_name.any_flag, &run),
			Self::RunWithList { run } => takes_a_tool(LIST_FLAG, &run),
		}
	}
}

impl From<&LookupError> for Exit {
	fn from(error: &LookupError) -> Self {
		match error.clone() {
			LookupError::Picker(_kind) => Self::IoError,
			LookupError::Resolve(resolve_error) => Self::from(&resolve_error),
			LookupError::RunWithAnyScope {
				run: _run,
				scope_name: _scope_name,
			} => Self::Usage,
			LookupError::RunWithList { run: _run } => Self::Usage,
		}
	}
}

fn takes_a_tool(flag: &str, run: &str) -> Prose {
	prose!(
		"{} takes a tool name, not run {}",
		resource::command(&[flag]),
		resource::path::file(Path::new(run))
	)
}
