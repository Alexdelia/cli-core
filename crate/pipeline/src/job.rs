use std::time::Duration;

use futures::future::LocalBoxFuture;

use crate::{Estimate, StopSignal, TaskId, WorkEnd};

pub trait Job {
	fn estimate(&self, id: &TaskId, elapsed: Duration) -> Estimate;
	fn is_followed(&self, id: &TaskId) -> bool;
	fn run(&self, id: &TaskId, stop: StopSignal, held: u32) -> LocalBoxFuture<'_, WorkEnd>;
}
