use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::Arc;

use clock::{Clock, SystemClock};
use futures::future::{Either, LocalBoxFuture, select};
use lockfile::LockFile;

use crate::retry_backoff::RetryBackoff;
use crate::slot_release::next_release;
use crate::{Budget, Grant};

const SLOT_DIR: &str = "budget";

pub struct MachineBudget {
	clock: Arc<dyn Clock>,
	slot_count: u32,
	slot_dir: PathBuf,
}

impl MachineBudget {
	#[must_use]
	pub fn open(lease_root: &Path, slot_count: u32) -> Self {
		Self::open_with_clock(lease_root, slot_count, Arc::new(SystemClock::start()))
	}

	#[must_use]
	pub fn open_with_clock(lease_root: &Path, slot_count: u32, clock: Arc<dyn Clock>) -> Self {
		Self {
			clock,
			slot_count: slot_count.max(1),
			slot_dir: lease_root.join(SLOT_DIR),
		}
	}

	fn slot_path(&self, slot: u32) -> PathBuf {
		self.slot_dir.join(format!("slot-{slot}.lock"))
	}

	fn take<'this>(
		&'this self,
		min: usize,
		limit: impl Fn() -> usize + 'this,
	) -> LocalBoxFuture<'this, io::Result<Grant>> {
		Box::pin(async move {
			fs::create_dir_all(&self.slot_dir)?;
			let mut backoff = RetryBackoff::new();
			loop {
				let mut released = pin!(next_release());
				let _: bool = released.as_mut().enable();
				if let Some(held) = self.try_take_all(min, limit())? {
					let held_count = u32::try_from(held.len()).unwrap_or(u32::MAX);
					return Ok(Grant::holding_slots(held, held_count));
				}
				if let Either::Right(_) = select(released, self.clock.sleep(backoff.delay())).await
				{
					backoff.advance();
				}
			}
		})
	}

	fn try_take_all(&self, min: usize, limit: usize) -> io::Result<Option<Vec<LockFile>>> {
		let mut held = Vec::new();
		for slot in 0..self.slot_count {
			if held.len() >= limit {
				break;
			}
			if let Some(lock) = LockFile::try_exclusive(&self.slot_path(slot))? {
				held.push(lock);
			}
		}
		Ok((held.len() >= min).then_some(held))
	}
}

impl fmt::Debug for MachineBudget {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("MachineBudget")
			.field("slot_count", &self.slot_count)
			.field("slot_dir", &self.slot_dir)
			.finish_non_exhaustive()
	}
}

impl Budget for MachineBudget {
	fn acquire(&self, weight: u32) -> LocalBoxFuture<'_, io::Result<Grant>> {
		let count = slot_usize(weight.min(self.slot_count));
		self.take(count, move || count)
	}

	fn acquire_at_least<'this>(
		&'this self,
		min: u32,
		share: &'this dyn Fn() -> u32,
	) -> LocalBoxFuture<'this, io::Result<Grant>> {
		let count = slot_usize(min.min(self.slot_count));
		let slot_count = self.slot_count;
		self.take(count, move || {
			slot_usize(slot_count.div_euclid(share().max(1))).max(count)
		})
	}
}

fn slot_usize(slot: u32) -> usize {
	usize::try_from(slot).unwrap_or(usize::MAX)
}
