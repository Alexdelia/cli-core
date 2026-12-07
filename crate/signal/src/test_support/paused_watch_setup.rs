use app::test_support::paused_runtime::paused_runtime;
use clock::SystemClock;
use proc::SignalSource;
use ui::test_support::run_input::START;

use crate::SignalWatchSetup;

pub(crate) fn paused_watch_setup(signal_source: &dyn SignalSource) -> SignalWatchSetup<'_> {
	SignalWatchSetup {
		clock: || SystemClock::at(START),
		runtime: paused_runtime,
		signal_source,
	}
}
