use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use crate::program::{Program, executable};
use crate::runner::{SpawnError, SpawnErrorKind};

const ANY_EXECUTE_BIT: u32 = 0o111;
const LAUNCHER: &str = "setsid";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Access {
	Allowed = 2,
	Denied = 1,
	Missing = 0,
}

struct Resolution {
	access: Access,
	path: PathBuf,
}

pub(crate) fn require_target(program: &Program) -> Result<(), SpawnError> {
	let search_path = program
		.env_list()
		.iter()
		.rfind(|setting| setting.name == "PATH")
		.map(|setting| setting.value.clone())
		.or_else(|| env::var_os("PATH"))
		.unwrap_or_default();
	let resolution = resolve(Path::new(executable(program)), program.cwd(), &search_path);
	match resolution.access {
		Access::Allowed => Ok(()),
		Access::Denied => Err(failure(
			SpawnErrorKind::NotExecutable,
			io::ErrorKind::PermissionDenied,
		)),
		Access::Missing => Err(failure(SpawnErrorKind::NotFound, io::ErrorKind::NotFound)),
	}
}

pub(crate) fn launcher() -> Result<PathBuf, SpawnError> {
	launcher_on(&env::var_os("PATH").unwrap_or_default())
}

pub(super) fn launcher_on(search_path: &OsStr) -> Result<PathBuf, SpawnError> {
	let resolution = resolve(Path::new(LAUNCHER), Path::new(""), search_path);
	if resolution.access == Access::Allowed {
		Ok(resolution.path)
	} else {
		Err(failure(
			SpawnErrorKind::LauncherMissing,
			io::ErrorKind::NotFound,
		))
	}
}

fn failure(kind: SpawnErrorKind, source: io::ErrorKind) -> SpawnError {
	SpawnError {
		kind,
		source: io::Error::from(source),
	}
}

fn resolve(name: &Path, cwd: &Path, search_path: &OsStr) -> Resolution {
	let candidate_list = if name.components().count() > 1 {
		vec![cwd.join(name)]
	} else {
		env::split_paths(search_path)
			.map(|directory| cwd.join(directory).join(name))
			.collect()
	};
	let none = Resolution {
		access: Access::Missing,
		path: name.to_path_buf(),
	};
	candidate_list
		.into_iter()
		.map(|path| Resolution {
			access: access(&path),
			path,
		})
		.fold(none, |best, next| {
			if next.access > best.access {
				next
			} else {
				best
			}
		})
}

fn access(candidate: &Path) -> Access {
	match fs::metadata(candidate) {
		Ok(metadata)
			if metadata.is_file() && metadata.permissions().mode() & ANY_EXECUTE_BIT != 0 =>
		{
			Access::Allowed
		}
		Ok(_) => Access::Denied,
		Err(_) => Access::Missing,
	}
}
