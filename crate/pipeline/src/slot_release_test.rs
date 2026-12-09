use std::pin::pin;

use futures::FutureExt as _;

use crate::slot_release::{announce_release, next_release};

#[tokio::test]
async fn announced_release_completes_an_enabled_wait() {
	let mut released = pin!(next_release());
	let _: bool = released.as_mut().enable();
	announce_release();
	assert!(released.now_or_never().is_some());
}

#[tokio::test]
async fn release_announced_before_the_wait_is_not_remembered() {
	announce_release();
	assert!(next_release().now_or_never().is_none());
}
