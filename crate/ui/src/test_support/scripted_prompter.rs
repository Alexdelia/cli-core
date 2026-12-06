use std::collections::VecDeque;
use std::io;
use std::thread;

use super::asked_list::AskedList;
use crate::ask::{AskError, Prompter};
use crate::console::Mode;
use crate::fragment::Fragment;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptedAnswer {
	Confirm(bool),
	Interrupt,
	Pick(Option<usize>),
	WaitUntilInterrupted,
}

#[derive(Debug)]
pub struct ScriptedPrompter {
	answer_list: VecDeque<ScriptedAnswer>,
	asked: AskedList,
}

impl ScriptedPrompter {
	#[must_use]
	pub fn asked(&self) -> AskedList {
		self.asked.clone()
	}

	#[must_use]
	pub fn new(answer_list: Vec<ScriptedAnswer>) -> Self {
		Self {
			answer_list: answer_list.into(),
			asked: AskedList::default(),
		}
	}

	fn next(&mut self, interrupted: &dyn Fn() -> bool) -> Result<ScriptedAnswer, AskError> {
		match self.answer_list.pop_front() {
			None => Err(AskError::Io(io::Error::from(io::ErrorKind::UnexpectedEof))),
			Some(ScriptedAnswer::Interrupt) => Err(AskError::Interrupted),
			Some(ScriptedAnswer::WaitUntilInterrupted) => {
				while !interrupted() {
					thread::yield_now();
				}
				Err(AskError::Interrupted)
			}
			Some(answer) => Ok(answer),
		}
	}
}

impl Prompter for ScriptedPrompter {
	fn confirm(
		&mut self,
		question: &[Fragment],
		_: Mode,
		interrupted: &dyn Fn() -> bool,
	) -> Result<bool, AskError> {
		self.asked.push(question);
		match self.next(interrupted)? {
			ScriptedAnswer::Confirm(yes) => Ok(yes),
			other @ (ScriptedAnswer::Interrupt
			| ScriptedAnswer::Pick(_)
			| ScriptedAnswer::WaitUntilInterrupted) => Err(misfit(other)),
		}
	}

	fn pick(
		&mut self,
		item_list: &[Fragment],
		_: Mode,
		interrupted: &dyn Fn() -> bool,
	) -> Result<Option<usize>, AskError> {
		self.asked.push(item_list);
		match self.next(interrupted)? {
			ScriptedAnswer::Pick(picked) => Ok(picked),
			other @ (ScriptedAnswer::Confirm(_)
			| ScriptedAnswer::Interrupt
			| ScriptedAnswer::WaitUntilInterrupted) => Err(misfit(other)),
		}
	}
}

fn misfit(answer: ScriptedAnswer) -> AskError {
	AskError::Io(io::Error::new(
		io::ErrorKind::InvalidInput,
		format!("{answer:?}"),
	))
}
