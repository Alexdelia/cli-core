use std::io;
use std::path::PathBuf;

use super::resolve::no_run;
use super::resolve_error::ResolveError;
use super::run_scope_name::RunScopeName;
use super::scope_filter::ScopeFilter;
use crate::event::Notice;
use crate::layout::{self, LineShape};
use crate::prose::Prose;
use crate::resource::{self, Label};
use crate::serializer::plain_text;
use crate::test_support::scope_name::WORKTREE;
use crate::test_support::shown::markup_line;
use crate::{label, prose};

fn root() -> PathBuf {
	PathBuf::from("/log")
}

fn ambiguous() -> ResolveError {
	ResolveError::Ambiguous {
		candidate_list: vec!["a".to_owned(), "b".to_owned()],
		prefix: "2026".to_owned(),
	}
}

#[test]
fn resolve_error_message() {
	assert_eq!(
		no_run(&root()).to_string(),
		"no run recorded yet under /log"
	);
	assert_eq!(
		ResolveError::NotFound {
			prefix: "2026".to_owned(),
			root: root(),
		}
		.to_string(),
		"no run under /log starts with 2026"
	);
	assert_eq!(
		ResolveError::Io {
			kind: io::ErrorKind::PermissionDenied,
			root: root(),
		}
		.to_string(),
		"cannot read runs under /log: permission denied"
	);
	assert_eq!(
		ambiguous().to_string(),
		"run 2026 is ambiguous, candidates: a b"
	);
}

fn no_match(process: Option<Label>, scope: ScopeFilter) -> ResolveError {
	ResolveError::NoMatch {
		process,
		root: root(),
		scope,
		scope_name: WORKTREE,
	}
}

fn any_worktree_help() -> Prose {
	prose!(
		"{} searches every worktree",
		resource::hinted_command(&["--any-worktree"])
	)
}

#[test]
fn no_match_names_its_scope() {
	let anywhere = no_match(None, ScopeFilter::Any);
	assert_eq!(anywhere.to_string(), "no matching run under /log");
	assert_eq!(anywhere.help(), None);
	let doctor = no_match(Some(label!("doctor")), ScopeFilter::Any);
	assert_eq!(doctor.to_string(), "no run of doctor under /log");
	assert_eq!(doctor.help(), None);
	let inside = no_match(
		Some(label!("doctor")),
		ScopeFilter::Inside("/home/demo/dev/demo-1".to_owned()),
	);
	assert_eq!(
		inside.to_string(),
		"no run of doctor in this worktree /home/demo/dev/demo-1"
	);
	assert_eq!(inside.help(), Some(any_worktree_help()));
	let outside = no_match(Some(label!("doctor")), ScopeFilter::Outside);
	assert_eq!(outside.to_string(), "no run of doctor outside any worktree");
	assert_eq!(outside.help(), Some(any_worktree_help()));
}

#[test]
fn only_a_scoped_no_match_has_help() {
	assert_eq!(ambiguous().help(), None);
	assert_eq!(no_run(&root()).help(), None);
}

#[test]
fn resolve_names_the_app_scope_flag() {
	let workspace = RunScopeName {
		any_flag: "--all-workspace",
		noun: "workspace",
	};
	let of_scope = |scope| ResolveError::NoMatch {
		process: None,
		root: root(),
		scope,
		scope_name: workspace,
	};
	let inside = of_scope(ScopeFilter::Inside("/srv/demo".to_owned()));
	assert_eq!(
		inside.to_string(),
		"no matching run in this workspace /srv/demo"
	);
	assert_eq!(
		plain_text(&inside.help().unwrap()),
		"--all-workspace searches every workspace"
	);
	let outside = of_scope(ScopeFilter::Outside);
	assert_eq!(outside.to_string(), "no matching run outside any workspace");
	assert_eq!(outside.help(), inside.help());
}

#[test]
fn no_match_flag_is_a_resource() {
	let error = no_match(None, ScopeFilter::Outside);
	let notice = Notice {
		help: error.help(),
		prose: error.prose(),
	};
	let line_list: Vec<String> = layout::error(&notice, LineShape::Log)
		.iter()
		.map(markup_line)
		.collect();
	assert_eq!(
		line_list,
		[
			"{keyword}error{/}: no matching run outside any worktree",
			"{keyword}help{/}: {hinted_command}--any-worktree{/} searches every worktree"
		]
	);
}

#[test]
fn resolve_error_candidate_is_each_a_resource() {
	assert_eq!(
		markup_line(&layout::error(&ambiguous().prose().into(), LineShape::Log)[0]),
		"{keyword}error{/}: run {path.file}2026{/} is ambiguous, candidates: {path.file}a{/} {path.file}b{/}"
	);
}
