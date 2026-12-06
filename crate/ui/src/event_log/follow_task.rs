use std::path::Path;

use clock::Clock;
use jiff::Timestamp;

use super::follow_run::follow;
use super::newer_schema_wait::wait_newer_schema;
use super::render_error::RenderError;
use crate::console::{Mode, Stdio};
use crate::event::{FollowEnd, SCHEMA};
use crate::projection::{FollowedEnd, TaskFilter, mode_projection};

pub async fn follow_task(
	dir: &Path,
	label_prefix: &str,
	started: Timestamp,
	stdio: &mut Stdio,
	mode: Mode,
	clock: &dyn Clock,
	released: &(dyn Fn() -> bool + Sync),
) -> Result<FollowEnd, RenderError> {
	let end = FollowedEnd::default();
	let filter = TaskFilter::new(
		label_prefix,
		started,
		dir.to_path_buf(),
		mode.live,
		mode_projection(mode, false),
		end.clone(),
	);
	match follow(dir, stdio, vec![Box::new(filter)], clock, released, &|| {
		false
	})
	.await
	{
		Err(RenderError::Schema {
			expected: _expected,
			found,
			run: _run,
		}) if found > SCHEMA => wait_newer_schema(dir, found, stdio, mode, clock, released).await,
		followed => followed.map(|()| end.read()),
	}
}
