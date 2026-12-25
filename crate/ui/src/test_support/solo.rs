use std::path::{Path, PathBuf};

use tempfile::TempDir;

use crate::event::{Record, TerminalSize};
use crate::projection::{Frame, Projection, RunState};

#[derive(Debug)]
pub(crate) struct Solo<P> {
	_scratch_dir: Option<TempDir>,
	projection: P,
	state: RunState,
}

impl<P> Solo<P>
where
	P: Projection,
{
	pub(crate) fn abandon(&mut self) -> Frame {
		self.projection.abandon()
	}

	pub(crate) fn apply(&mut self, record: &Record) -> Frame {
		let line = self.state.observe(record);
		self.projection.apply(&self.state, record, line.as_ref())
	}

	pub(crate) fn end_live(&mut self) -> Frame {
		self.projection.end_live()
	}

	pub(crate) fn erase_live(&mut self) -> Frame {
		self.projection.erase_live()
	}

	pub(crate) fn feed(&mut self, record_list: &[Record]) {
		for record in record_list {
			let _frame = self.apply(record);
		}
	}

	pub(crate) fn hold_live(&mut self) -> Frame {
		self.projection.hold_live()
	}

	pub(crate) fn in_dir(projection: P, run_dir: &Path) -> Self {
		Self {
			_scratch_dir: None,
			projection,
			state: RunState::new(PathBuf::from(run_dir)),
		}
	}

	pub(crate) fn new(projection: P) -> Self {
		let scratch_dir = tempfile::tempdir().unwrap();
		let solo = Self::in_dir(projection, scratch_dir.path());
		Self {
			_scratch_dir: Some(scratch_dir),
			..solo
		}
	}

	pub(crate) fn redraw_live(&mut self) -> Frame {
		self.projection.redraw_live(&self.state)
	}

	pub(crate) fn release_live(&mut self) -> Frame {
		self.projection.release_live(&self.state)
	}

	pub(crate) fn resize(&mut self, size: Option<TerminalSize>) -> Frame {
		self.projection.resize(size)
	}

	pub(crate) fn settle_live(&mut self) -> Frame {
		self.projection.settle_live(&self.state)
	}
}
