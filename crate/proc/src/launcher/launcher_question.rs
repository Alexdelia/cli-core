use std::ffi::{OsStr, OsString};
use std::io;
use std::process::{Output, Stdio};

use rustix::io::Errno;
use tokio::process::Command;

use super::launch::END_OF_OPTION_LIST;
use super::launch_end::ANSWER;
use super::session_launcher::{SessionLauncher, WAIT};
use crate::program::UninheritedEnv;

const MAKER: &[u8] = b"util-linux";
const VERSION: &str = "--version";

pub(super) fn launches(
	launcher: &SessionLauncher,
	uninherited: UninheritedEnv,
) -> io::Result<bool> {
	let mut question = Command::new(launcher.executable());
	for name in uninherited.name_list() {
		let _: &mut Command = question.env_remove(name);
	}
	question
		.args(question_word_list(launcher))
		.stdin(Stdio::null())
		.stderr(Stdio::null())
		.as_std_mut()
		.output()
		.map_or_else(never_started, |output| Ok(is_right(launcher, &output)))
}

fn is_right(launcher: &SessionLauncher, output: &Output) -> bool {
	if launcher.own_word_list().is_some() {
		return output.status.code() == Some(ANSWER);
	}
	output.status.success()
		&& output
			.stdout
			.windows(MAKER.len())
			.any(|window| window == MAKER)
}

pub(super) fn never_started(error: io::Error) -> io::Result<bool> {
	match Errno::from_io_error(&error) {
		Some(Errno::NOENT | Errno::ACCESS | Errno::NOEXEC) => Ok(false),
		_ => Err(error),
	}
}

fn question_word_list(launcher: &SessionLauncher) -> Vec<OsString> {
	launcher.own_word_list().map_or_else(
		|| {
			[
				OsStr::new(WAIT),
				OsStr::new(END_OF_OPTION_LIST),
				launcher.executable().as_os_str(),
				OsStr::new(VERSION),
			]
			.map(OsStr::to_owned)
			.to_vec()
		},
		|word_list| word_list.iter().map(OsString::from).collect(),
	)
}
