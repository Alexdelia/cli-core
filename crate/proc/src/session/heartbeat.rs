use std::time::Duration;

use jiff::Timestamp;

use super::session_handle::Session;
use crate::runner::LocalFuture;

const TICK_COST: usize = size_of::<Timestamp>();

pub(super) fn tick_while_running<'session>(
	session: &'session Session<'_>,
) -> LocalFuture<'session, ()> {
	let clock = session.clock();
	Box::pin(async move {
		loop {
			while !session.running().any() {
				session.running().started().await;
			}
			let start = clock.elapsed();
			while session.running().any() {
				clock.sleep_until(next_beat(start, clock.elapsed())).await;
				if session.running().any() && !session.log_hold().any() {
					let permit = session.journal().reserve(TICK_COST).await;
					session.journal().run_tick(clock.now(), permit);
				}
			}
		}
	})
}

pub(super) const fn next_beat(start: Duration, now: Duration) -> Duration {
	start.saturating_add(Duration::from_secs(
		now.saturating_sub(start).as_secs().saturating_add(1),
	))
}
