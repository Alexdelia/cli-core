use std::io;

use crate::console::{Mode, Stdio};
use crate::event::{Stream, TerminalSize};
use crate::projection::fit_line;
use crate::serializer::Ansi;
use crate::styled_line::StyledLine;
use crate::terminal_escape::{AUTOWRAP_OFF, AUTOWRAP_ON, LINE_END, erase_live_region};

#[derive(Clone, Copy, Debug, Default)]
pub struct LiveBoard {
	height: usize,
}

impl LiveBoard {
	pub fn draw(
		&mut self,
		stdio: &mut Stdio,
		mode: Mode,
		line_list: &[StyledLine],
		size: Option<TerminalSize>,
	) -> io::Result<()> {
		let serializer = Ansi::new(
			mode.theme,
			mode.glyph_on(Stream::Stdout),
			mode.color_on(Stream::Stdout),
		);
		let col_count = size.map(|known| usize::from(known.cols));
		let mut text = erase_live_region(self.height);
		if !line_list.is_empty() {
			let rendered_list: Vec<String> = line_list
				.iter()
				.map(|line| fit_line(&serializer, line, col_count))
				.collect();
			text.push_str(AUTOWRAP_OFF);
			text.push_str(&rendered_list.join(LINE_END));
			text.push_str(AUTOWRAP_ON);
		}
		self.height = line_list.len();
		stdio.write_raw(text.as_bytes())
	}

	pub fn erase(&mut self, stdio: &mut Stdio) -> io::Result<()> {
		if self.height == 0 {
			return Ok(());
		}
		let text = erase_live_region(self.height);
		self.height = 0;
		stdio.write_raw(text.as_bytes())
	}

	pub fn finish(self, stdio: &mut Stdio) -> io::Result<()> {
		if self.height == 0 {
			return Ok(());
		}
		stdio.write_raw(LINE_END.as_bytes())
	}

	#[must_use]
	pub const fn new() -> Self {
		Self { height: 0 }
	}
}
