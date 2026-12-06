use std::path::Path;

use crate::event::TerminalSize;
use crate::run_dir::run_header;

#[must_use]
pub fn recorded_size(dir: &Path) -> Option<TerminalSize> {
	run_header(dir)?.size
}
