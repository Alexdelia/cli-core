use std::path::{Path, PathBuf};

use super::buffer_capacity::BUFFER_CAPACITY;
use super::drained::Drained;
use super::event_file_error::EventFileError;
use super::event_tail::EventTail;
use super::render_error::RenderError;
use crate::console::Stdio;
use crate::event::{Event, TerminalSize};
use crate::projection::{Projection, Projector, Sink};
use crate::run_file_name::EVENT_FILE_NAME;

const DRAIN_CHUNK_BYTE_COUNT: usize = BUFFER_CAPACITY;

#[derive(Debug)]
pub(super) struct RunRender {
	dir: PathBuf,
	ended: bool,
	projector: Projector,
	tail: EventTail,
}

impl RunRender {
	pub(super) fn drain(
		&mut self,
		stdio: &mut Stdio,
		interrupted: &dyn Fn() -> bool,
	) -> Result<Drained, RenderError> {
		let mut drained = Drained::Chunk;
		while drained == Drained::Chunk && !interrupted() {
			drained = self.drain_chunk(stdio)?;
		}
		Ok(drained)
	}

	pub(super) fn drain_chunk(&mut self, stdio: &mut Stdio) -> Result<Drained, RenderError> {
		let budget = self.tail.consumed().saturating_add(DRAIN_CHUNK_BYTE_COUNT);
		while self.tail.consumed() < budget {
			let Some(record) = self
				.tail
				.next_record()
				.map_err(|error| self.failed(error))?
			else {
				let frame = self.projector.settle_live();
				return write_console(stdio, frame).map(|()| Drained::End);
			};
			self.ended |= matches!(
				record.event,
				Event::Summary {
					cached: _cached,
					duration_ms: _duration_ms,
					failed: _failed,
					outcome: _outcome,
					passed: _passed,
					skipped: _skipped,
					total: _total,
					waiting: _waiting,
				}
			);
			let frame = self.projector.apply(&record);
			write_console(stdio, frame)?;
		}
		Ok(Drained::Chunk)
	}

	pub(super) fn end_live(&mut self, stdio: &mut Stdio) -> Result<(), RenderError> {
		let frame = self.projector.end_live();
		write_console(stdio, frame)
	}

	pub(super) fn erase_live(&mut self, stdio: &mut Stdio) -> Result<(), RenderError> {
		let frame = self.projector.erase_live();
		write_console(stdio, frame)
	}

	fn failed(&self, error: EventFileError) -> RenderError {
		RenderError::from_event_file(&self.dir, error)
	}

	pub(super) fn finish(&self) -> Result<(), RenderError> {
		self.tail.finish().map_err(|error| self.failed(error))
	}

	pub(super) fn hold_live(&mut self, stdio: &mut Stdio) -> Result<(), RenderError> {
		let frame = self.projector.hold_live();
		write_console(stdio, frame)
	}

	pub(super) const fn is_ended(&self) -> bool {
		self.ended
	}

	pub(super) fn open(
		dir: &Path,
		projection_list: Vec<Box<dyn Projection>>,
	) -> Result<Self, RenderError> {
		EventTail::open(&dir.join(EVENT_FILE_NAME))
			.map(|tail| Self {
				dir: dir.to_path_buf(),
				ended: false,
				projector: Projector::new(dir.to_path_buf(), projection_list),
				tail,
			})
			.map_err(|error| RenderError::from_event_file(dir, error))
	}

	pub(super) fn release_live(&mut self, stdio: &mut Stdio) -> Result<(), RenderError> {
		let frame = self.projector.release_live();
		write_console(stdio, frame)
	}

	pub(super) fn resize(
		&mut self,
		stdio: &mut Stdio,
		size: Option<TerminalSize>,
	) -> Result<(), RenderError> {
		let frame = self.projector.resize(size);
		write_console(stdio, frame)
	}
}

fn write_console(stdio: &mut Stdio, frame: Vec<(Sink, String)>) -> Result<(), RenderError> {
	let console_frame = frame
		.into_iter()
		.filter_map(|(sink, text)| sink.console_stream().map(|stream| (stream, text)));
	for (stream, text) in console_frame {
		stdio.write(stream, &text).map_err(RenderError::write)?;
	}
	Ok(())
}
