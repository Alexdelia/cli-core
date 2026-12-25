use std::path::Path;

use ui::{Mode, RenderError, Stdio};
#[cfg(not(feature = "report"))]
use ui::{render_report, render_run};
#[cfg(feature = "report")]
use ui::{render_report_with, render_run_with};

#[cfg(feature = "report")]
use crate::view_config::view_config;
use crate::{RunSelector, View};

#[cfg(feature = "report")]
pub(crate) fn render_view(
	view: View,
	selector: &RunSelector,
	run_dir: &Path,
	stdio: &mut Stdio,
	mode: Mode,
	interrupted: &dyn Fn() -> bool,
) -> Result<(), RenderError> {
	let render = match view {
		View::Replay => render_run_with,
		View::Report => render_report_with,
	};
	let config = view_config(view, selector.report);
	render(run_dir, stdio, mode, selector.debug, config, interrupted)
}

#[cfg(not(feature = "report"))]
pub(crate) fn render_view(
	view: View,
	selector: &RunSelector,
	run_dir: &Path,
	stdio: &mut Stdio,
	mode: Mode,
	interrupted: &dyn Fn() -> bool,
) -> Result<(), RenderError> {
	let render = match view {
		View::Replay => render_run,
		View::Report => render_report,
	};
	render(run_dir, stdio, mode, selector.debug, interrupted)
}
