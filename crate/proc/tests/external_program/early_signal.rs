use std::env;
use std::ffi::OsString;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;

use proc::test_support::debug_record::debug_list;
use proc::{ChildEvent, End, Program, Runner as _, Signal};
use rustix::fs::{CWD, FileType, Mode, mknodat};
use ui::{ChildExit, label};

use crate::real_session::{REAL, bash, program_on_path, real_session};

const INNER_ENV: &str = "EARLY_SIGNAL_INNER";
const MARKER_ENV: &str = "EARLY_SIGNAL_MARKER";
const INNER_TEST: &str = "early_signal::signal_before_the_session_exists";
const ONE_PASSED: &str = "test result: ok. 1 passed;";

#[test]
#[ignore = "child of signal_before_setsid_ends_the_launcher, which puts a slow setsid on its PATH"]
fn signal_before_the_session_exists() {
	let (Some(_), Some(marker_path)) = (env::var_os(INNER_ENV), env::var_os(MARKER_ENV)) else {
		return;
	};
	let marker = PathBuf::from(marker_path);
	let script = format!("touch '{}'; exec sleep 37", marker.display());
	let run = real_session(async |session| {
		let mut child = REAL.spawn(&bash(&script), None, session.clock()).unwrap();
		let pid = child.pid().expect("no child pid");
		child.signal(Signal::Terminate).unwrap();
		let mut exit = None;
		while let Some(event) = child.next().await {
			if let ChildEvent::Exited(status) = event {
				exit = status;
			}
		}
		(pid, exit)
	});
	let (pid, exit) = run.value;
	assert_eq!(exit, Some(ChildExit::Signal(15)));
	assert!(!marker.exists());
	let sent = (
		"proc::real::process_child".to_owned(),
		format!("signal sent to the launcher before its session signal=Terminate pid={pid}"),
	);
	assert!(
		debug_list(&run.record_list).contains(&sent),
		"{:?}",
		debug_list(&run.record_list)
	);
}

#[test]
fn signal_before_setsid_ends_the_launcher() {
	let tmp = tempfile::tempdir().unwrap();
	let bin = tmp.path().join("bin");
	fs::create_dir_all(&bin).unwrap();
	let hold = tmp.path().join("hold");
	mknodat(CWD, &hold, FileType::Fifo, Mode::RUSR | Mode::WUSR, 0).unwrap();
	let launcher = bin.join("setsid");
	fs::write(
		&launcher,
		format!(
			"#!{}\nread -r -t 5 <>'{}'\nexec '{}' \"$@\"\n",
			program_on_path("bash").display(),
			hold.display(),
			program_on_path("setsid").display()
		),
	)
	.unwrap();
	fs::set_permissions(&launcher, Permissions::from_mode(0o755)).unwrap();
	let mut path = OsString::from(&bin);
	path.push(":");
	path.push(env::var_os("PATH").unwrap_or_default());
	let inner = Program::new(env::current_exe().unwrap(), tmp.path())
		.arg_list(["--exact", INNER_TEST, "--ignored", "--nocapture"])
		.env_clear()
		.env("PATH", path)
		.env("HOME", tmp.path())
		.env("TMPDIR", tmp.path())
		.env(INNER_ENV, "1")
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
