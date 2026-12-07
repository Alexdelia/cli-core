use std::io;
use std::path::Path;

use ui::{EVENT_FILE_NAME, EventFileError, EventTail, Record, RenderError};

#[derive(Default)]
pub(super) struct LeaderTail {
	broken: Option<RenderError>,
	tail: Option<EventTail>,
}

impl LeaderTail {
	pub(super) fn ended(self) -> Result<(), RenderError> {
		self.broken.map_or(Ok(()), Err)
	}

	pub(super) fn next_record(&mut self, run_dir: &Path) -> Option<Record> {
		let tail = self.tail.as_mut()?;
		tail.next_record().unwrap_or_else(|error| {
			self.tail = None;
			self.broken = Some(RenderError::from_event_file(run_dir, error));
			None
		})
	}

	pub(super) fn opened(self, run_dir: &Path) -> Self {
		if self.tail.is_some() || self.broken.is_some() {
			return self;
		}
		match EventTail::open(&run_dir.join(EVENT_FILE_NAME)) {
			Ok(tail) => Self {
				broken: None,
				tail: Some(tail),
			},
			Err(EventFileError::Read(error)) if error.kind() == io::ErrorKind::NotFound => {
				Self::default()
			}
			Err(error) => Self {
				broken: Some(RenderError::from_event_file(run_dir, error)),
				tail: None,
			},
		}
	}
}
