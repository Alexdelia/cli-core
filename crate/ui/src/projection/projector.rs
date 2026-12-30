use std::fmt::{self, Debug, Formatter};
use std::path::PathBuf;

use super::{Projection, RunState, Sink};
use crate::event::{Record, TaskId, TerminalSize};

pub struct Projector {
	projection_list: Vec<Box<dyn Projection>>,
	state: RunState,
}

impl Projector {
	pub fn abandon(&mut self) -> Vec<(Sink, String)> {
		self.projection_list
			.iter_mut()
			.flat_map(|projection| projection.abandon().0)
			.collect()
	}

	pub fn apply(&mut self, record: &Record) -> Vec<(Sink, String)> {
		let line = self.state.observe(record);
		self.projection_list
			.iter_mut()
			.flat_map(|projection| projection.apply(&self.state, record, line.as_ref()).0)
			.collect()
	}

	pub fn end_live(&mut self) -> Vec<(Sink, String)> {
		self.projection_list
			.iter_mut()
			.flat_map(|projection| projection.end_live().0)
			.collect()
	}

	pub fn erase_live(&mut self) -> Vec<(Sink, String)> {
		self.projection_list
			.iter_mut()
			.flat_map(|projection| projection.erase_live().0)
			.collect()
	}

	pub fn hold_live(&mut self) -> Vec<(Sink, String)> {
		self.projection_list
			.iter_mut()
			.flat_map(|projection| projection.hold_live().0)
			.collect()
	}

	pub(crate) fn lose_log(&mut self, id: TaskId) {
		self.state.lose_log(id);
	}

	#[must_use]
	pub fn new(run_dir: PathBuf, projection_list: Vec<Box<dyn Projection>>) -> Self {
		Self {
			projection_list,
			state: RunState::new(run_dir),
		}
	}

	pub fn release_live(&mut self) -> Vec<(Sink, String)> {
		self.projection_list
			.iter_mut()
			.flat_map(|projection| projection.release_live(&self.state).0)
			.collect()
	}

	pub fn resize(&mut self, size: Option<TerminalSize>) -> Vec<(Sink, String)> {
		self.projection_list
			.iter_mut()
			.flat_map(|projection| projection.resize(size).0)
			.collect()
	}

	pub fn settle_live(&mut self) -> Vec<(Sink, String)> {
		self.projection_list
			.iter_mut()
			.flat_map(|projection| projection.settle_live(&self.state).0)
			.collect()
	}

	#[must_use]
	pub const fn state(&self) -> &RunState {
		&self.state
	}
}

impl Debug for Projector {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("Projector")
			.field("state", &self.state)
			.finish_non_exhaustive()
	}
}
