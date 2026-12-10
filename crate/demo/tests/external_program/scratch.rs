use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use assert_cmd::{Command, cargo_bin_cmd};
use proc::Program;
use tempfile::TempDir;
use ui::Event;
use ui::test_support::recorded::event_list;

use crate::sandboxed_program::{sandboxed_command, sandboxed_program};

pub(crate) const APP_NAME: &str = "demo";

pub(crate) struct Scratch {
	dir: TempDir,
}

impl Scratch {
	pub(crate) fn app_root(&self) -> PathBuf {
		let uid = fs::metadata(self.path()).unwrap().uid();
		self.path().join(format!("{APP_NAME}-{uid}"))
	}

	pub(crate) fn bash(&self, scenario: &str) -> Command {
		self.bash_with(scenario, env!("CARGO_BIN_EXE_demo"))
	}

	pub(crate) fn bash_with(&self, scenario: &str, first_argument: &str) -> Command {
		let mut command = sandboxed_command(Command::new("bash"), self.path());
		let _configured = command.args([
			"--norc",
			"--noprofile",
			"-c",
			scenario,
			"bash",
			first_argument,
		]);
		command
	}

	pub(crate) fn demo(&self) -> Command {
		sandboxed_command(cargo_bin_cmd!("demo"), self.path())
	}

	pub(crate) fn event_list(&self) -> Vec<Event> {
		event_list(&self.latest_run_dir()).unwrap()
	}

	pub(crate) fn exec(&self) -> Command {
		let mut command = self.demo();
		let _configured = command.arg("exec");
		command
	}

	pub(crate) fn latest_event_file(&self) -> PathBuf {
		self.latest_run_dir().join("events.jsonl")
	}

	pub(crate) fn latest_run_dir(&self) -> PathBuf {
		self.app_root().join("log").join("latest")
	}

	pub(crate) fn latest_run_log(&self) -> PathBuf {
		self.latest_run_dir().join("run.log")
	}

	pub(crate) fn latest_task_log(&self, label: &str) -> PathBuf {
		self.latest_run_dir().join(format!("{label}.log"))
	}

	pub(crate) fn new() -> Self {
		Self {
			dir: TempDir::new().unwrap(),
		}
	}

	pub(crate) fn path(&self) -> &Path {
		self.dir.path()
	}

	pub(crate) fn terminal_demo<const N: usize>(&self, argument_list: [&str; N]) -> Program {
		sandboxed_program(
			Program::new(env!("CARGO_BIN_EXE_demo"), self.path()).arg_list(argument_list),
			self.path(),
		)
	}
}

pub(crate) fn text(byte_list: &[u8]) -> String {
	String::from_utf8(byte_list.to_vec()).unwrap()
}
