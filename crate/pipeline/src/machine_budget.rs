use std::fmt;
use std::fs;
use std::io;
use std::mem;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use clock::{Clock, SystemClock};
use futures::future::LocalBoxFuture;
use lockfile::LockFile;

use crate::retry_backoff::RetryBackoff;
use crate::turn_queue::TurnQueue;
use crate::until_taken::until_taken;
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
			if min == 0 {
				return Ok(Grant::holding_slots((), 0));
			}
			let queue = TurnQueue::new(&self.slot_dir, self.clock.as_ref());
			let turn = queue.take_turn().await?;
			let held = self.take_slot_list(min, limit).await?;
			let held_count = u32::try_from(held.len()).unwrap_or(u32::MAX);
			let grant = Grant::holding_slots(held, held_count);
			drop(turn);
			Ok(grant)
		})
	}

	fn take_free_slot(&self, held: &mut Vec<Grant>, limit: usize) -> io::Result<()> {
		for slot in 0..self.slot_count {
			if held.len() >= limit {
				break;
			}
			if let Some(lock) = LockFile::try_exclusive(&self.slot_path(slot))? {
				held.push(Grant::holding(lock));
			}
		}
		Ok(())
	}

	fn take_slot_list<'this>(
		&'this self,
		min: usize,
		limit: impl Fn() -> usize + 'this,
	) -> LocalBoxFuture<'this, io::Result<Vec<Grant>>> {
		let mut held = Vec::new();
		until_taken(self.clock.as_ref(), RetryBackoff::for_slot(), move || {
			self.take_free_slot(&mut held, limit())?;
			Ok((held.len() >= min).then(|| mem::take(&mut held)))
		})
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
