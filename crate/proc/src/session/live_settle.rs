use std::io;
use std::thread::Scope;
use std::time::Duration;

use clock::Clock;
use tokio::runtime::Builder;
use tokio_util::sync::{CancellationToken, DropGuard};

use crate::cancel::alongside;
use crate::journal::Journal;
use crate::runner::LocalFuture;

const SETTLE_DELAY: Duration = Duration::from_millis(50);

pub(super) fn settle_beside_body<'scope, 'env>(
	scope: &'scope Scope<'scope, 'env>,
	clock: &'env dyn Clock,
	journal: &Journal,
) -> DropGuard {
	let changed = journal.clone();
	let stop = CancellationToken::new();
	let stopped = stop.clone();
	let _thread = scope.spawn(move || {
		let _settled: io::Result<()> =
			Builder::new_current_thread()
				.enable_time()
				.build()
				.map(|runtime| {
					runtime.block_on(alongside(
						stopped.cancelled(),
						settle_after_change(clock, &changed),
					));
				});
	});
	stop.drop_guard()
}

fn settle_after_change<'journal>(
	clock: &'journal dyn Clock,
	journal: &'journal Journal,
) -> LocalFuture<'journal, ()> {
	Box::pin(async move {
		loop {
			journal.report().live_changed().await;
			clock
				.sleep_until(clock.elapsed().saturating_add(SETTLE_DELAY))
				.await;
			journal.report().settle_live();
		}
	})
}
