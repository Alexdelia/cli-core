use std::io;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use proc::{End, Interrupt, ProcError, SpawnErrorKind};
use ui::run_dir::{CreateError, ResolveError, RunScopeName, ScopeFilter};
use ui::{ChildExit, LogError, RenderError};

use super::Exit;

const CANT_CREATE: i32 = 73;
const DATA_ERROR: i32 = 65;
const IO_ERROR: i32 = 74;
const UNAVAILABLE: i32 = 69;
const USAGE: i32 = 64;

#[test]
fn exit_code_is_its_sysexits_value() {
	let code_list = [
		Exit::Ok,
		Exit::Usage,
		Exit::DataError,
		Exit::NoInput,
		Exit::Unavailable,
		Exit::OsError,
		Exit::CantCreate,
		Exit::IoError,
		Exit::TempFail,
		Exit::NoPermission,
		Exit::Config,
		Exit::Code(3),
	]
	.map(Exit::code);
	let expected: [i32; 12] = [0, 64, 65, 66, 69, 71, 73, 74, 75, 77, 78, 3];
	assert_eq!(code_list, expected);
}

#[test]
fn child_zero_is_ok() {
	assert_eq!(Exit::child(0), Exit::Ok);
}

#[test]
fn child_keeps_its_code_and_rejects_one_out_of_range() {
	assert_eq!(Exit::child(3), Exit::Code(3));
	assert_eq!(Exit::child(130), Exit::Code(130));
	assert_eq!(Exit::child(255), Exit::Code(255));
	assert_eq!(Exit::child(256), Exit::OsError);
	assert_eq!(Exit::child(-1), Exit::OsError);
}

#[test]
fn signaled_is_128_plus_the_signal() {
	assert_eq!(Exit::signaled(2), Exit::Code(130));
	assert_eq!(Exit::signaled(15), Exit::Code(143));
}

#[test]
fn signaled_saturates_instead_of_overflowing() {
	assert_eq!(Exit::signaled(i32::MAX), Exit::OsError);
}

#[test]
fn interrupted_ask_is_the_received_signal_else_ctrl_c() {
	assert_eq!(Exit::interrupted_ask(None), Exit::Code(130));
	assert_eq!(
		Exit::interrupted_ask(Some(Interrupt::Terminate)),
		Exit::Code(143)
	);
}

#[test]
fn proc_error_maps_to_its_sysexits_code() {
	let unrecorded = ProcError::Unrecorded {
		argv: vec!["git".to_owned()],
	};
	assert_eq!(Exit::from(&ProcError::LogBroken), Exit::IoError);
	assert_eq!(Exit::from(&ProcError::Cancelled), Exit::Unavailable);
	assert_eq!(Exit::from(&unrecorded), Exit::DataError);
	assert_eq!(Exit::from(ProcError::Cancelled), Exit::Unavailable);
}

#[test]
fn log_error_maps_to_its_sysexits_code() {
	let create = LogError::Create(Arc::new(CreateError {
		dir: PathBuf::from("/tmp"),
		source: io::ErrorKind::PermissionDenied.into(),
	}));
	let append = LogError::Append(Arc::new(io::ErrorKind::StorageFull.into()));
	let sink = LogError::Sink(Arc::new(io::ErrorKind::BrokenPipe.into()));
	assert_eq!(Exit::from(&create).code(), CANT_CREATE);
	assert_eq!(Exit::from(&append).code(), IO_ERROR);
	assert_eq!(Exit::from(&sink).code(), IO_ERROR);
}

#[test]
fn resolve_error_maps_to_its_sysexits_code() {
	let root = PathBuf::from("/log");
	let no_run = ResolveError::NoRun { root: root.clone() };
	let not_found = ResolveError::NotFound {
		root: root.clone(),
		prefix: "2026".to_owned(),
	};
	let ambiguous = ResolveError::Ambiguous {
		prefix: "2026".to_owned(),
		candidate_list: Vec::new(),
	};
	let no_match = ResolveError::NoMatch {
		root: root.clone(),
		process: None,
		scope: ScopeFilter::Any,
		scope_name: RunScopeName {
			any_flag: "--all",
			noun: "project",
		},
	};
	let unreadable = ResolveError::Io {
		root,
		kind: io::ErrorKind::PermissionDenied,
	};
	assert_eq!(Exit::from(&no_run).code(), UNAVAILABLE);
	assert_eq!(Exit::from(&not_found).code(), UNAVAILABLE);
	assert_eq!(Exit::from(&no_match).code(), UNAVAILABLE);
	assert_eq!(Exit::from(&ambiguous).code(), USAGE);
	assert_eq!(Exit::from(&unreadable).code(), IO_ERROR);
}

#[test]
fn render_error_maps_to_its_sysexits_code() {
	let event_file = PathBuf::from("/log/run/events.jsonl");
	let read = RenderError::Read {
		event_file: event_file.clone(),
		source: Arc::new(io::ErrorKind::NotFound.into()),
	};
	let decode = RenderError::Decode {
		event_file,
		line: 1,
	};
	let schema = RenderError::Schema {
		run: PathBuf::from("/log/run"),
		found: 3,
		expected: 2,
	};
	let write = RenderError::Write(Arc::new(io::ErrorKind::BrokenPipe.into()));
	assert_eq!(Exit::from(&read).code(), IO_ERROR);
	assert_eq!(Exit::from(&decode).code(), DATA_ERROR);
	assert_eq!(Exit::from(&schema).code(), DATA_ERROR);
	assert_eq!(Exit::from(&write).code(), IO_ERROR);
}

#[test]
fn end_follows_the_shell_convention() {
	let case_list = [
		(End::Exited(Some(ChildExit::Code(0))), Exit::Ok),
		(End::Exited(Some(ChildExit::Code(3))), Exit::Code(3)),
		(End::Exited(Some(ChildExit::Signal(9))), Exit::Code(137)),
		(End::Exited(None), Exit::Unavailable),
		(End::SpawnFailed(SpawnErrorKind::NotFound), Exit::Code(127)),
		(
			End::SpawnFailed(SpawnErrorKind::NotExecutable),
			Exit::Code(126),
		),
		(End::SpawnFailed(SpawnErrorKind::Other), Exit::Code(126)),
		(
			End::SpawnFailed(SpawnErrorKind::LauncherMissing),
			Exit::Code(126),
		),
		(
			End::SpawnFailed(SpawnErrorKind::Unrecorded),
			Exit::Code(126),
		),
	];
	for (end, expected) in case_list {
		assert_eq!(Exit::from(end), expected, "{end:?}");
	}
}

#[test]
fn exit_maps_to_the_process_exit_code() {
	let code_list = [Exit::Ok, Exit::Usage, Exit::Code(130), Exit::Code(255)].map(ExitCode::from);
	let expected = [0_u8, 64, 130, 255].map(ExitCode::from);
	assert_eq!(code_list, expected);
}
