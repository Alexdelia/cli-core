use std::io;

use super::{Mode, Stdio};
use crate::event::{Notice, Stream};
use crate::layout::LineShape;
use crate::styled_line::StyledLine;

pub(super) type NoticeLayout = fn(&Notice, LineShape) -> Vec<StyledLine>;

pub(super) fn report_notice(
	stdio: &mut Stdio,
	mode: Mode,
	notice: &Notice,
	layout: NoticeLayout,
) -> io::Result<()> {
	let serializer = mode.serializer(Stream::Stderr);
	let text: String = layout(notice, mode.stderr_shape)
		.iter()
		.flat_map(|line| [serializer.line(line), "\n".to_owned()])
		.collect();
	stdio.write(Stream::Stderr, &text)
}
