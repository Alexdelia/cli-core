use std::env;
use std::ffi::OsString;
use std::fs::{self, Permissions};
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};

use proc::{End, Program};
use rustix::fs::{CWD, FileType, Mode, mknodat};
use ui::{ChildExit, label};

use crate::real_session::{program_on_path, real_session};

const INNER_ENV: &str = "REPLACED_LAUNCHER_INNER";
const MARKER_ENV: &str = "REPLACED_LAUNCHER_MARKER";
pub(crate) const SECRET_NAME: &str = "REPLACED_LAUNCHER_SECRET";
const FOREIGN_SCRIPT: &str =
	"printf '%s\\n' \"${REPLACED_LAUNCHER_SECRET-withheld}\" >>\"$HOME/asked\"
printf 'Usage: setsid [-c] PROG ARGS\\n' >&2\nexit 1\n";
const ONE_PASSED: &str = "test result: ok. 1 passed;";

pub(crate) enum LauncherStyle {
	Foreign,
	Forking,
	Missing,
	Slow,
}

impl LauncherStyle {
	fn path(&self, sandbox: &Path) -> OsString {
		let bin = sandbox.join("bin");
		fs::create_dir_all(&bin).unwrap();
		let setsid = program_on_path("setsid").display().to_string();
		match *self {
			Self::Foreign => behind(&bin, FOREIGN_SCRIPT),
			Self::Forking => behind(&bin, &format!("'{setsid}' \"$@\"\nexit $?\n")),
			Self::Missing => without_launcher(&bin),
			Self::Slow => {
				let hold = sandbox.join("hold");
				mknodat(CWD, &hold, FileType::Fifo, Mode::RUSR | Mode::WUSR, 0).unwrap();
				let hold_path = hold.display();
				let wait = format!("[[ ${{!#}} == --version ]] || read -r -t 5 <>'{hold_path}'");
				behind(&bin, &format!("{wait}\nexec '{setsid}' \"$@\"\n"))
			}
		}
	}
}

fn behind(bin: &Path, script: &str) -> OsString {
	let launcher = bin.join("setsid");
	let bash = program_on_path("bash");
	let content = format!("#!{bash}\n{script}", bash = bash.display());
	fs::write(&launcher, content).unwrap();
	fs::set_permissions(&launcher, Permissions::from_mode(0o755)).unwrap();
	let mut path = OsString::from(bin);
	path.push(":");
	path.push(env::var_os("PATH").unwrap_or_default());
	path
}

fn without_launcher(bin: &Path) -> OsString {
	for name in ["bash", "sleep"] {
		symlink(program_on_path(name), bin.join(name)).unwrap();
	}
	OsString::from(bin)
}

pub(crate) fn inner_marker() -> Option<PathBuf> {
	env::var_os(MARKER_ENV)
		.filter(|_| env::var_os(INNER_ENV).is_some())
		.map(PathBuf::from)
}

pub(crate) fn passes_behind(style: &LauncherStyle, inner_test: &str) {
	let tmp = tempfile::tempdir().unwrap();
	let inner = Program::new(env::current_exe().unwrap(), tmp.path())
		.arg_list(["--exact", inner_test, "--ignored", "--nocapture"])
		.env_clear()
		.env("PATH", style.path(tmp.path()))
		.env("HOME", tmp.path())
		.env("TMPDIR", tmp.path())
		.env(INNER_ENV, "1")
		.env(SECRET_NAME, "told")
		.env(MARKER_ENV, tmp.path().join("ran"))
		.capture_stdout();
	let program = match env::var_os("LLVM_PROFILE_FILE") {
		Some(profile) => inner.env("LLVM_PROFILE_FILE", profile),
		None => inner,
	};
	let run = real_session(async |session| session.run(label!("inner"), None, program).await);
	let finished = run.value.unwrap();
	let output = String::from_utf8_lossy(&finished.stdout);
	assert_eq!(
		finished.end,
		End::Exited(Some(ChildExit::Code(0))),
		"{output}"
	);
	assert!(output.contains(ONE_PASSED), "{output}");
}
