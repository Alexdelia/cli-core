use std::path::Path;

use clock::Clock;

use super::lock_wait::wait_lock_release;
use super::render_error::RenderError;
use crate::console::{Mode, Stdio, report_warning};
use crate::event::{FollowEnd, Notice, SCHEMA};
use crate::prose;
use crate::prose::Prose;
use crate::resource::{number, path};

fn waiting(dir: &Path, found: u32) -> Prose {
	prose!(
		"run {} has schema {}, this version reads schema {}, waiting for it to end",
		path::file(dir),
		number(u64::from(found)),
		number(u64::from(SCHEMA))
	)
}

pub(super) async fn wait_newer_schema(
	dir: &Path,
	found: u32,
	stdio: &mut Stdio,
	mode: Mode,
	clock: &dyn Clock,
	released: &(dyn Fn() -> bool + Sync),
) -> Result<FollowEnd, RenderError> {
	report_warning(stdio, mode, &Notice::from(waiting(dir, found))).map_err(RenderError::write)?;
	wait_lock_release(dir, clock, released).await;
	Ok(FollowEnd::Unread)
}
