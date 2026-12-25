use std::path::Path;

use app::Exit;
use signal::SignalWatch;
#[cfg(not(feature = "report"))]
use ui::follow_report;
use ui::{Mode, Stdio};
#[cfg(feature = "report")]
use ui::{ReportConfig, follow_report_with};

use crate::RunSelector;
use crate::render_exit::render_exit;

pub(crate) fn follow_run(
	run_dir: &Path,
	selector: &RunSelector,
	#[cfg(feature = "report")] config: ReportConfig,
	mode: Mode,
	error_mode: Mode,
	stdio: &mut Stdio,
	watch: &SignalWatch<'_>,
) -> Exit {
	let show_debug = selector.debug;
	match watch.interruptible(stdio, async |followed_stdio, clock| {
		#[cfg(feature = "report")]
		let followed =
			follow_report_with(run_dir, followed_stdio, mode, show_debug, config, clock).await;
		#[cfg(not(feature = "report"))]
		let followed = follow_report(run_dir, followed_stdio, mode, show_debug, clock).await;
		followed
	}) {
		Ok(rendered) => render_exit(rendered, stdio, error_mode),
		Err(exit) => exit,
	}
}
