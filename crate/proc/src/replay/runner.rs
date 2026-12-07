use std::cell::RefCell;
use std::io;
use std::path::Path;

use clock::Clock;
use rustix::io::Errno;
use ui::{EventFile, TerminalSize};

use super::ReplayError;
use super::recorded_task::RecordedTask;
use super::recording::recorded_task_list;
use super::replay_child::ReplayChild;
use crate::program::Program;
use crate::redaction::Redaction;
use crate::runner::{Child, Runner, SpawnError, SpawnErrorKind};

#[derive(Debug)]
pub struct Replay {
	redaction: Redaction,
	task_list: RefCell<Vec<RecordedTask>>,
}

impl Replay {
	#[must_use]
	pub fn empty() -> Self {
		Self {
			redaction: Redaction::new(None, None),
			task_list: RefCell::default(),
		}
	}

	pub fn from_event_file(event_file: &Path, redaction: Redaction) -> Result<Self, ReplayError> {
		let file = EventFile::read(event_file)?;
		let record_list = file.record_list().collect::<Result<Vec<_>, _>>()?;
		Ok(Self {
			redaction,
			task_list: RefCell::new(recorded_task_list(record_list)),
		})
	}

	fn take(&self, argv: &[String], cwd: &str) -> Option<RecordedTask> {
		let mut task_list = self.task_list.borrow_mut();
		let index = task_list.iter().position(|task| task.matches(argv, cwd))?;
		Some(task_list.remove(index))
	}

	#[must_use]
	pub fn unconsumed(&self) -> Vec<Vec<String>> {
		self.task_list
			.borrow()
			.iter()
			.map(|task| task.argv().to_vec())
			.collect()
	}
}

impl Runner for Replay {
	fn check_directory(&self, _cwd: &Path) -> io::Result<()> {
		Ok(())
	}

	fn spawn<'clock>(
		&self,
		program: &Program,
		_size: Option<TerminalSize>,
		clock: &'clock dyn Clock,
	) -> Result<Box<dyn Child + 'clock>, SpawnError> {
		let invocation = program.invocation();
		let argv: Vec<String> = invocation
			.argv
			.iter()
			.map(|argument| self.redaction.text(argument))
			.collect();
		let cwd = self.redaction.text(&invocation.cwd);
		let task = self.take(&argv, &cwd).ok_or_else(unrecorded)?;
		if task.spawned() {
			Ok(Box::new(ReplayChild::new(task, clock)))
		} else {
			Err(not_found())
		}
	}
}

fn unrecorded() -> SpawnError {
	SpawnError {
		kind: SpawnErrorKind::Unrecorded,
		source: io::Error::from(io::ErrorKind::NotFound),
	}
}

fn not_found() -> SpawnError {
	SpawnError {
		kind: SpawnErrorKind::NotFound,
		source: io::Error::from(Errno::NOENT),
	}
}
