use app::{Exit, fail};
use ui::{Mode, RenderError, Stdio};

pub(crate) fn render_exit(
	rendered: Result<(), RenderError>,
	stdio: &mut Stdio,
	mode: Mode,
) -> Exit {
	match rendered {
		Ok(()) => Exit::Ok,
		Err(error) if error.is_broken_pipe() => Exit::from(&error),
		Err(error) => fail(stdio, mode, &error.prose(), Exit::from(&error)),
	}
}
