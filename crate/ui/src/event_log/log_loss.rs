use std::io;
use std::path::Path;

use crate::prose;
use crate::prose::Prose;
use crate::resource::{io_error, path};
use crate::run_dir::CreateError;

#[derive(Default)]
pub(super) struct LogLoss {
	prose: Option<Prose>,
	told: bool,
}

impl LogLoss {
	pub(super) fn keep(&mut self, run_dir: &Path, error: &io::Error) {
		let _: &mut Prose = self.prose.get_or_insert_with(|| {
			prose!(
				"cannot write run log in {}: {}, the run goes on without it",
				path::file(run_dir),
				io_error(error)
			)
		});
	}

	pub(super) fn refused(error: &CreateError) -> Self {
		Self {
			prose: Some(prose!(
				"cannot create run log in {}: {}, the run goes on without it",
				path::file(&error.dir),
				io_error(&error.source)
			)),
			told: false,
		}
	}

	pub(super) fn take_untold(&mut self) -> Option<Prose> {
		if self.told {
			return None;
		}
		self.told = self.prose.is_some();
		self.prose.clone()
	}
}
