use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use proc::Interrupt;
use tempfile::TempDir;
use ui::Record;

pub(crate) struct RealRun<T> {
	pub _tmp: TempDir,
	pub elapsed: Duration,
	pub interrupt: Option<Interrupt>,
	pub record_list: Vec<Record>,
	pub run_dir: PathBuf,
	pub value: T,
}

impl<T, R> RealRun<(T, R)> {
	pub(super) fn split(self) -> (RealRun<T>, R) {
		let Self {
			_tmp: tmp,
			elapsed,
			interrupt,
			record_list,
			run_dir,
			value: (value, rest),
		} = self;
		let run = RealRun {
			_tmp: tmp,
			elapsed,
			interrupt,
			record_list,
			run_dir,
			value,
		};
		(run, rest)
	}
}

impl<T> RealRun<T> {
	pub(crate) fn task_log(&self, label: &str) -> String {
		fs::read_to_string(self.run_dir.join(format!("{label}.log"))).unwrap()
	}
}

#[derive(Clone, Copy)]
pub(crate) enum Time {
	Paused,
	Real,
}

pub(crate) struct InteractiveRun<T> {
	pub cooked: bool,
	pub run: RealRun<T>,
	pub screen: Vec<u8>,
}

impl<T> InteractiveRun<T> {
	pub(crate) fn shows(&self, text: &[u8]) -> bool {
		self.screen.windows(text.len()).any(|window| window == text)
	}
}
