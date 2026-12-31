use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::pin;
use std::sync::atomic::{AtomicU32, Ordering};

use super::shared_reading::SharedReading;
use crate::test_support::poll_once::poll_once;

const FIRST: [u32; 1] = [1];
const SECOND: [u32; 1] = [2];

#[test]
fn question_after_a_reading_is_answered_by_a_new_one() {
	let reading = SharedReading::new();
	assert_eq!(*reading.ask(|| FIRST.to_vec()), FIRST);
	assert_eq!(*reading.ask(|| SECOND.to_vec()), SECOND);
}

#[tokio::test]
async fn questions_asked_together_share_the_reading_that_began_after_them() {
	let reading = SharedReading::new();
	let count = AtomicU32::new(0);
	let read = || vec![count.fetch_add(1, Ordering::SeqCst).saturating_add(1)];
	let shared = tokio::join!(
		reading.ask_together(read),
		reading.ask_together(read),
		reading.ask_together(read),
	);
	assert_eq!([&*shared.0, &*shared.1, &*shared.2], [FIRST; 3]);
	assert_eq!(*reading.ask_together(read).await, SECOND);
}

#[test]
fn question_asked_during_a_reading_is_answered_by_the_next_one() {
	let reading = SharedReading::new();
	let mut asked = pin!(reading.ask_together(|| SECOND.to_vec()));
	let running = reading.ask(|| {
		assert_eq!(poll_once(asked.as_mut()), None);
		FIRST.to_vec()
	});
	assert_eq!(*running, FIRST);
	assert_eq!(poll_once(asked).as_deref(), Some(SECOND.as_slice()));
}

#[test]
fn reader_that_fails_leaves_the_next_question_an_answer() {
	let reading = SharedReading::new();
	let failed = catch_unwind(AssertUnwindSafe(|| {
		reading.ask(|| panic!("no list")).to_vec()
	}));
	drop(failed.unwrap_err());
	assert_eq!(*reading.ask(|| FIRST.to_vec()), FIRST);
}
