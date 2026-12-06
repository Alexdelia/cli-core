use crate::console::{Mode, Stdio};
use crate::event::Stream;
use crate::event_log::RenderError;
use crate::layout::{LineShape, run_line};
use crate::run_dir::RunSummary;

pub fn render_run_list(
	stdio: &mut Stdio,
	mode: Mode,
	list: &[RunSummary],
) -> Result<(), RenderError> {
	let serializer = mode.serializer(Stream::Stdout);
	let shape = LineShape::of(mode);
	let mut text = String::new();
	for summary in list {
		text.push_str(&serializer.line(&run_line(summary, shape)));
		text.push('\n');
	}
	stdio
		.write(Stream::Stdout, &text)
		.map_err(RenderError::write)
}
