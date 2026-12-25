use std::path::Path;

use super::drained::Drained;
use super::render_error::RenderError;
use super::run_render::RunRender;
use crate::console::{Mode, Stdio};
use crate::projection::{Projection, mode_projection, mode_report};
#[cfg(feature = "report")]
use crate::projection::{replay_dispatch, report_dispatch};
#[cfg(feature = "report")]
use crate::report::ReportConfig;

pub fn render_report(
	dir: &Path,
	stdio: &mut Stdio,
	mode: Mode,
	show_debug: bool,
	interrupted: &dyn Fn() -> bool,
) -> Result<(), RenderError> {
	render(
		dir,
		stdio,
		vec![Box::new(mode_report(mode, show_debug))],
		interrupted,
	)
}

#[cfg(feature = "report")]
pub fn render_report_with(
	dir: &Path,
	stdio: &mut Stdio,
	mode: Mode,
	show_debug: bool,
	config: ReportConfig,
	interrupted: &dyn Fn() -> bool,
) -> Result<(), RenderError> {
	render(
		dir,
		stdio,
		vec![Box::new(report_dispatch(mode, show_debug, config))],
		interrupted,
	)
}

pub fn render_run(
	dir: &Path,
	stdio: &mut Stdio,
	mode: Mode,
	show_debug: bool,
	interrupted: &dyn Fn() -> bool,
) -> Result<(), RenderError> {
	render(
		dir,
		stdio,
		vec![mode_projection(mode, show_debug)],
		interrupted,
	)
}

#[cfg(feature = "report")]
pub fn render_run_with(
	dir: &Path,
	stdio: &mut Stdio,
	mode: Mode,
	show_debug: bool,
	config: ReportConfig,
	interrupted: &dyn Fn() -> bool,
) -> Result<(), RenderError> {
	render(
		dir,
		stdio,
		vec![Box::new(replay_dispatch(mode, show_debug, config))],
		interrupted,
	)
}

fn render(
	dir: &Path,
	stdio: &mut Stdio,
	projection_list: Vec<Box<dyn Projection>>,
	interrupted: &dyn Fn() -> bool,
) -> Result<(), RenderError> {
	let mut run = RunRender::open(dir, projection_list)?;
	match run.drain(stdio, interrupted)? {
		Drained::Chunk => run.erase_live(stdio),
		Drained::End => {
			let ended = run.end_live(stdio);
			let finished = run.finish();
			ended.and(finished)
		}
	}
}
