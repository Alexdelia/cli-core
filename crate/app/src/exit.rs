use std::process::ExitCode;

use proc::{End, Interrupt, ProcError, SpawnErrorKind};
use ui::run_dir::ResolveError;
use ui::{ChildExit, LogError, RenderError};

const SIGNAL_BASE: i32 = 128;
const NOT_FOUND: u8 = 127;
const NOT_EXECUTABLE: u8 = 126;

/// <https://github.com/openbsd/src/blob/master/include/sysexits.h>
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
	CantCreate,
	Code(u8),
	Config,
	DataError,
	IoError,
	NoInput,
	NoPermission,
	Ok,
	OsError,
	TempFail,
	Unavailable,
	Usage,
}

impl Exit {
	const fn byte(self) -> u8 {
		match self {
			Self::CantCreate => 73,
			Self::Code(code) => code,
			Self::Config => 78,
			Self::DataError => 65,
			Self::IoError => 74,
			Self::NoInput => 66,
			Self::NoPermission => 77,
			Self::Ok => 0,
			Self::OsError => 71,
			Self::TempFail => 75,
			Self::Unavailable => 69,
			Self::Usage => 64,
		}
	}

	#[must_use]
	pub fn child(code: i32) -> Self {
		match u8::try_from(code) {
			Ok(0) => Self::Ok,
			Ok(exit_code) => Self::Code(exit_code),
			Err(_) => Self::OsError,
		}
	}

	#[must_use]
	pub fn code(self) -> i32 {
		i32::from(self.byte())
	}

	#[must_use]
	pub fn interrupted_ask(received: Option<Interrupt>) -> Self {
		Self::signaled(received.unwrap_or(Interrupt::Interrupt).number())
	}

	#[must_use]
	pub fn signaled(signal: i32) -> Self {
		Self::child(SIGNAL_BASE.saturating_add(signal))
	}
}

impl From<&LogError> for Exit {
	fn from(error: &LogError) -> Self {
		match *error {
			LogError::Create(_) => Self::CantCreate,
			LogError::Append(_) | LogError::Sink(_) => Self::IoError,
		}
	}
}

impl From<&ResolveError> for Exit {
	fn from(error: &ResolveError) -> Self {
		match error.clone() {
			ResolveError::NoMatch {
				process: _process,
				root: _root,
				scope: _scope,
				scope_name: _scope_name,
			} => Self::Unavailable,
			ResolveError::NoRun { root: _root } => Self::Unavailable,
			ResolveError::NotFound {
				prefix: _prefix,
				root: _root,
			} => Self::Unavailable,
			ResolveError::Ambiguous {
				candidate_list: _candidate_list,
				prefix: _prefix,
			} => Self::Usage,
			ResolveError::Io {
				kind: _kind,
				root: _root,
			} => Self::IoError,
		}
	}
}

impl From<&RenderError> for Exit {
	fn from(error: &RenderError) -> Self {
		match error.clone() {
			RenderError::Decode {
				event_file: _event_file,
				line: _line,
			} => Self::DataError,
			RenderError::Schema {
				expected: _expected,
				found: _found,
				run: _run,
			} => Self::DataError,
			RenderError::Read {
				event_file: _event_file,
				source: _source,
			} => Self::IoError,
			RenderError::Write(_) => Self::IoError,
		}
	}
}

impl From<ProcError> for Exit {
	fn from(error: ProcError) -> Self {
		Self::from(&error)
	}
}

impl From<&ProcError> for Exit {
	fn from(error: &ProcError) -> Self {
		match error.clone() {
			ProcError::LogBroken => Self::IoError,
			ProcError::Cancelled => Self::Unavailable,
			#[cfg(feature = "report")]
			ProcError::ReportModeRequired => Self::DataError,
			ProcError::Unrecorded { argv: _argv } => Self::DataError,
		}
	}
}

impl From<End> for Exit {
	fn from(end: End) -> Self {
		match end {
			End::Exited(Some(ChildExit::Code(code))) => Self::child(code),
			End::Exited(Some(ChildExit::Signal(signal))) => Self::signaled(signal),
			End::Exited(None) => Self::Unavailable,
			End::SpawnFailed(SpawnErrorKind::NotFound) => Self::Code(NOT_FOUND),
			End::SpawnFailed(
				SpawnErrorKind::NotExecutable
				| SpawnErrorKind::LauncherMissing
				| SpawnErrorKind::Other
				| SpawnErrorKind::Unrecorded,
			) => Self::Code(NOT_EXECUTABLE),
		}
	}
}

impl From<Exit> for ExitCode {
	fn from(exit: Exit) -> Self {
		Self::from(exit.byte())
	}
}
