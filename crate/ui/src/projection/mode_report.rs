use super::split_append::split_append;
use super::{Append, Report, Sink};
use crate::console::Mode;
use crate::event::Stream;
use crate::layout::LineShape;

pub(crate) fn mode_report(mode: Mode, show_debug: bool) -> Report {
	let final_line = if mode.live {
		Append::new(
			mode.serializer(Stream::Stdout),
			false,
			Sink::Stdout,
			LineShape::Terminal,
		)
	} else {
		split_append(mode)
	};
	Report::over(final_line.showing_debug(show_debug))
}
