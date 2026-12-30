use std::env;
use std::ffi::OsStr;
use std::path::Path;

use super::executable_lookup::{Access, resolve};
use super::known_launcher::KnownLauncher;
use super::launcher_question::launches;
use super::launcher_refusal::{LauncherRefusal, SETSID};
use super::own_launcher::OwnLauncher;
use super::session_launcher::SessionLauncher;
use crate::program::UninheritedEnv;
use crate::runner::SpawnError;

static KNOWN: KnownLauncher = KnownLauncher::new();

pub(crate) fn usable_launcher(uninherited: UninheritedEnv) -> Result<SessionLauncher, SpawnError> {
	own_launcher(uninherited).map_or_else(Err, |found| {
		found.map_or_else(
			|| setsid_on(&env::var_os("PATH").unwrap_or_default(), uninherited),
			Ok,
		)
	})
}

fn own_launcher(uninherited: UninheritedEnv) -> Result<Option<SessionLauncher>, SpawnError> {
	OwnLauncher::registered().map_or(Ok(None), |own| {
		if_it_launches(SessionLauncher::own(own), uninherited)
	})
}

pub(super) fn setsid_on(
	search_path: &OsStr,
	uninherited: UninheritedEnv,
) -> Result<SessionLauncher, SpawnError> {
	let found = resolve(Path::new(SETSID), Path::new(""), search_path);
	if found.access != Access::Allowed {
		return Err(LauncherRefusal::MISSING.into_error());
	}
	if_it_launches(SessionLauncher::setsid(found.path.clone()), uninherited)
		.map_or_else(Err, |launcher| {
			launcher.ok_or_else(|| LauncherRefusal::foreign(found.path).into_error())
		})
}

fn if_it_launches(
	launcher: SessionLauncher,
	uninherited: UninheritedEnv,
) -> Result<Option<SessionLauncher>, SpawnError> {
	KNOWN
		.is_usable(launcher.executable(), || launches(&launcher, uninherited))
		.map(|is_usable| is_usable.then_some(launcher))
		.map_err(SpawnError::other)
}
