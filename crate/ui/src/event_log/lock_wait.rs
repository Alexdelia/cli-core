use std::path::Path;

use clock::Clock;

use super::follow_run::FOLLOW_SLICE;
use crate::run_dir::is_live;

pub(super) async fn wait_lock_release(
	dir: &Path,
	clock: &dyn Clock,
	released: &(dyn Fn() -> bool + Sync),
) {
	while !released() && matches!(is_live(dir), Ok(true)) {
		clock.sleep(FOLLOW_SLICE).await;
	}
}
