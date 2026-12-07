use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::fmt::{self, Debug, Formatter};
use std::io;
use std::path::Path;

use clock::Clock;
use ui::TerminalSize;

use super::scripted_child::ScriptedChild;
use crate::program::Program;
use crate::real::directory_check::check_directory;
use crate::runner::{Child, Runner, SpawnError, SpawnErrorKind};

type Script = Result<ScriptedChild, SpawnError>;

#[derive(Default)]
pub struct ScriptedRunner {
	script_map: RefCell<HashMap<Vec<String>, VecDeque<Script>>>,
	spawn_list: RefCell<Vec<Vec<String>>>,
	spawned_list: RefCell<Vec<(Program, Option<TerminalSize>)>>,
}

impl Debug for ScriptedRunner {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("ScriptedRunner").finish_non_exhaustive()
	}
}

impl ScriptedRunner {
	#[must_use]
	pub fn child(self, argv: &[&str], child: ScriptedChild) -> Self {
		self.script(argv, Ok(child))
	}

	#[must_use]
	pub fn failure(self, argv: &[&str], error: SpawnError) -> Self {
		self.script(argv, Err(error))
	}

	fn script(self, argv: &[&str], script: Script) -> Self {
		let key = argv.iter().map(|argument| (*argument).to_owned()).collect();
		self.script_map
			.borrow_mut()
			.entry(key)
			.or_default()
			.push_back(script);
		self
	}

	#[must_use]
	pub fn spawn_list(&self) -> Vec<Vec<String>> {
		self.spawn_list.borrow().clone()
	}

	#[must_use]
	pub fn spawned_list(&self) -> Vec<(Program, Option<TerminalSize>)> {
		self.spawned_list.borrow().clone()
	}
}

impl Runner for ScriptedRunner {
	fn check_directory(&self, cwd: &Path) -> io::Result<()> {
		check_directory(cwd)
	}

	fn spawn<'clock>(
		&self,
		program: &Program,
		size: Option<TerminalSize>,
		clock: &'clock dyn Clock,
	) -> Result<Box<dyn Child + 'clock>, SpawnError> {
		let argv = program.invocation().argv;
		self.spawn_list.borrow_mut().push(argv.clone());
		self.spawned_list.borrow_mut().push((program.clone(), size));
		let script = self
			.script_map
			.borrow_mut()
			.get_mut(&argv)
			.and_then(VecDeque::pop_front);
		let child = script.unwrap_or_else(|| Err(unrecorded()))?;
		Ok(Box::new(child.start(clock)))
	}
}

fn unrecorded() -> SpawnError {
	SpawnError {
		kind: SpawnErrorKind::Unrecorded,
		source: io::Error::from(io::ErrorKind::NotFound),
	}
}
