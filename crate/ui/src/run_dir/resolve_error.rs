use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::io;
use std::path::{Path, PathBuf};

use super::run_scope_name::RunScopeName;
use super::scope_filter::ScopeFilter;
use crate::fragment::Fragment;
use crate::prose;
use crate::prose::Prose;
use crate::prose_part::ProsePart;
use crate::resource::{self, Label, io_error, path};
use crate::serializer::plain_text;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolveError {
	Ambiguous {
		candidate_list: Vec<String>,
		prefix: String,
	},
	Io {
		kind: io::ErrorKind,
		root: PathBuf,
	},
	NoMatch {
		process: Option<Label>,
		root: PathBuf,
		scope: ScopeFilter,
		scope_name: RunScopeName,
	},
	NoRun {
		root: PathBuf,
	},
	NotFound {
		prefix: String,
		root: PathBuf,
	},
}

impl ResolveError {
	#[must_use]
	pub fn help(&self) -> Option<Prose> {
		let Self::NoMatch {
			process: _process,
			root: _root,
			scope,
			scope_name,
		} = self.clone()
		else {
			return None;
		};
		(scope != ScopeFilter::Any).then(|| {
			Prose::new(vec![
				ProsePart::Fragment(resource::hinted_command(&[scope_name.any_flag])),
				ProsePart::Text(format!(" searches every {}", scope_name.noun)),
			])
		})
	}

	#[must_use]
	pub fn prose(&self) -> Prose {
		match self.clone() {
			Self::Ambiguous {
				candidate_list,
				prefix,
			} => ambiguous(&prefix, &candidate_list),
			Self::Io { kind, root } => prose!(
				"cannot read runs under {}: {}",
				path::file(&root),
				io_error(&io::Error::from(kind))
			),
			Self::NoMatch {
				process,
				root,
				scope,
				scope_name,
			} => no_match(process, &root, scope, scope_name),
			Self::NoRun { root } => prose!("no run recorded yet under {}", path::file(&root)),
			Self::NotFound { prefix, root } => prose!(
				"no run under {} starts with {}",
				path::file(&root),
				run_name(&prefix)
			),
		}
	}
}

impl Display for ResolveError {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.write_str(&plain_text(&self.prose()))
	}
}

impl Error for ResolveError {}

fn ambiguous(prefix: &str, candidate_list: &[String]) -> Prose {
	let head = prose!("run {} is ambiguous, candidates:", run_name(prefix));
	let candidate_part_list = candidate_list.iter().flat_map(|candidate| {
		[
			ProsePart::Text(" ".to_owned()),
			ProsePart::Fragment(run_name(candidate)),
		]
	});
	Prose::new(
		head.into_part_list()
			.into_iter()
			.chain(candidate_part_list)
			.collect(),
	)
}

fn no_match(
	process: Option<Label>,
	root: &Path,
	scope: ScopeFilter,
	scope_name: RunScopeName,
) -> Prose {
	let head = process.map_or_else(
		|| prose!("no matching run"),
		|name| prose!("no run of {}", resource::label(name)),
	);
	let scope_part_list = match scope {
		ScopeFilter::Any => prose!(" under {}", path::file(root)).into_part_list(),
		ScopeFilter::Inside(scope_path) => vec![
			ProsePart::Text(format!(" in this {} ", scope_name.noun)),
			ProsePart::Fragment(path::file(Path::new(&scope_path))),
		],
		ScopeFilter::Outside => vec![ProsePart::Text(format!(" outside any {}", scope_name.noun))],
	};
	Prose::new([head.into_part_list(), scope_part_list].concat())
}

fn run_name(name: &str) -> Fragment {
	path::file(Path::new(name))
}
