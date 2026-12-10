use app::test_support::paused_runtime::paused_runtime;
use clock::SystemClock;
use proc::{Interrupt, SignalSource as _};
use ui::test_support::run_input::START;

use super::delivered_once::DeliveredOnce;

#[test]
fn only_the_first_listener_receives_the_interrupt() {
	let runtime = paused_runtime().unwrap();
	let _entered = runtime.enter();
	let clock = SystemClock::at(START);
	let source = DeliveredOnce::new(Interrupt::Hangup);
	let mut first = source.listen(&clock).unwrap();
	let mut later = source.listen(&clock).unwrap();
	assert_eq!(runtime.block_on(first.next()), Some(Interrupt::Hangup));
	assert_eq!(runtime.block_on(later.next()), None);
}
