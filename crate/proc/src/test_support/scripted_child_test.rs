use std::time::Duration;

use clock::{Clock as _, SystemClock};
use jiff::Timestamp;
use ui::{ChildExit, ChildLine, Stream};

use super::scripted_child::ScriptedChild;
use crate::runner::{Child as _, ChildChunk, ChildEvent, Signal};

fn millisecond(count: u64) -> Duration {
	Duration::from_millis(count)
}

#[tokio::test(start_paused = true)]
async fn scripted_child_yields_each_event_at_its_offset() {
	let clock = SystemClock::at(Timestamp::UNIX_EPOCH);
	clock.sleep(millisecond(1000)).await;
	let script = ScriptedChild::default()
		.chunk(millisecond(100), Stream::Stderr, &["a", "b"])
		.exit(millisecond(300), Some(ChildExit::Code(3)));
	let mut child = script.start(&clock);
	assert_eq!(
		child.next().await,
		Some(ChildEvent::Chunk(ChildChunk {
			stream: Stream::Stderr,
			line_list: vec![ChildLine::new("a"), ChildLine::new("b")],
			partial: None,
		}))
	);
	assert_eq!(clock.elapsed(), millisecond(1100));
	assert_eq!(
		child.next().await,
		Some(ChildEvent::Exited(Some(ChildExit::Code(3))))
	);
	assert_eq!(clock.elapsed(), millisecond(1300));
	assert_eq!(child.next().await, None);
	assert_eq!(script.poll_count(), 3);
}

#[tokio::test(start_paused = true)]
async fn scripted_child_exits_on_a_signal_and_ignores_a_later_signal() {
	let clock = SystemClock::at(Timestamp::UNIX_EPOCH);
	let script = ScriptedChild::default()
		.chunk(millisecond(500), Stream::Stdout, &["late"])
		.exit(millisecond(900), Some(ChildExit::Code(0)));
	let mut child = script.start(&clock);
	clock.sleep(millisecond(50)).await;
	child.signal(Signal::Terminate).unwrap();
	assert_eq!(
		child.next().await,
		Some(ChildEvent::Exited(Some(ChildExit::Signal(15))))
	);
	assert_eq!(clock.elapsed(), millisecond(50));
	child.signal(Signal::Kill).unwrap();
	assert_eq!(child.next().await, None);
	assert_eq!(
		script.signal_list(),
		[
			(millisecond(50), Signal::Terminate),
			(millisecond(50), Signal::Kill)
		]
	);
}

#[tokio::test(start_paused = true)]
async fn scripted_child_may_ignore_interrupt() {
	let clock = SystemClock::at(Timestamp::UNIX_EPOCH);
	let script = ScriptedChild::default()
		.ignoring_interrupt()
		.exit(millisecond(900), Some(ChildExit::Code(0)));
	let mut child = script.start(&clock);
	child.signal(Signal::Interrupt).unwrap();
	clock.sleep(millisecond(200)).await;
	child.signal(Signal::Kill).unwrap();
	assert_eq!(
		child.next().await,
		Some(ChildEvent::Exited(Some(ChildExit::Signal(9))))
	);
	assert_eq!(
		script.signal_list(),
		[
			(Duration::ZERO, Signal::Interrupt),
			(millisecond(200), Signal::Kill)
		]
	);
}

#[test]
fn scripted_child_debug_counts_its_events() {
	let script = ScriptedChild::default()
		.chunk(millisecond(100), Stream::Stderr, &["a"])
		.exit(millisecond(300), Some(ChildExit::Code(3)));
	assert_eq!(
		format!("{script:?}"),
		"ScriptedChild { event_count: 2, .. }"
	);
}
