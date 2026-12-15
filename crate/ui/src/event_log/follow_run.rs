use std::path::Path;
use std::time::Duration;

use clock::Clock;

use super::drained::Drained;
use super::live_follow::LiveFollow;
use super::render_error::RenderError;
use super::run_render::RunRender;
use super::yield_now::yield_now;
use crate::console::{Mode, Stdio};
#[cfg(feature = "report")]
use crate::projection::report_dispatch;
use crate::projection::{Projection, mode_projection, mode_report};
#[cfg(feature = "report")]
use crate::report::ReportConfig;
use crate::run_dir::is_live;

pub(super) const FOLLOW_SLICE: Duration = Duration::from_millis(100);

pub(super) async fn follow(
	dir: &Path,
	stdio: &mut Stdio,
	projection_list: Vec<Box<dyn Projection>>,
	clock: &dyn Clock,
	released: &(dyn Fn() -> bool + Sync),
	satisfied: &(dyn Fn() -> bool + Sync),
) -> Result<(), RenderError> {
	let mut following = LiveFollow::new(RunRender::open(dir, projection_list)?, stdio);
	loop {
		let released_now = released();
		let live = matches!(is_live(dir), Ok(true));
		following.fit_terminal()?;
		while following.drain_chunk()? == Drained::Chunk && !satisfied() {
			yield_now().await;
		}
		if released_now || satisfied() || !live || following.is_ended() {
			return following.settle();
		}
		clock.sleep(FOLLOW_SLICE).await;
	}
}

pub async fn follow_replay(
	dir: &Path,
	stdio: &mut Stdio,
	mode: Mode,
	show_debug: bool,
	clock: &dyn Clock,
) -> Result<(), RenderError> {
	follow(
		dir,
		stdio,
		vec![mode_projection(mode, show_debug)],
		clock,
		&|| false,
		&|| false,
	)
	.await
}

pub async fn follow_report(
	dir: &Path,
	stdio: &mut Stdio,
	mode: Mode,
	show_debug: bool,
	clock: &dyn Clock,
) -> Result<(), RenderError> {
	let projection_list: Vec<Box<dyn Projection>> = vec![Box::new(mode_report(mode, show_debug))];
	follow(dir, stdio, projection_list, clock, &|| false, &|| false).await
}

#[cfg(feature = "report")]
pub async fn follow_report_with(
	dir: &Path,
	stdio: &mut Stdio,
	mode: Mode,
	show_debug: bool,
	config: ReportConfig,
	clock: &dyn Clock,
) -> Result<(), RenderError> {
	follow(
		dir,
		stdio,
		vec![Box::new(report_dispatch(mode, show_debug, config))],
		clock,
		&|| false,
		&|| false,
	)
	.await
}
