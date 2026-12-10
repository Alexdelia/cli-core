use std::path::Path;

use app::Exit;
use signal::SignalWatch;
use ui::{Mode, Stdio, follow_report};

use crate::render_exit::render_exit;

pub(crate) fn follow_run(
	run_dir: &Path,
	mode: Mode,
	show_debug: bool,
	error_mode: Mode,
	stdio: &mut Stdio,
	watch: &SignalWatch<'_>,
) -> Exit {
	match watch.interruptible(stdio, async |followed_stdio, clock| {
		follow_report(run_dir, followed_stdio, mode, show_debug, clock).await
	}) {
		Ok(rendered) => render_exit(rendered, stdio, error_mode),
		Err(exit) => exit,
	}
}
