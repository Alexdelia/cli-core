use std::fmt;
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;
use std::pin::Pin;
use std::time::Duration;

use clock::Clock;
use rustix::fs::{FlockOperation, flock};
use rustix::io::Errno;

const POLL: Duration = Duration::from_millis(100);
const PRIVATE_FILE_MODE: u32 = 0o600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockWait {
	Cancelled,
	Held,
	Taken,
}

#[derive(Debug)]
pub struct HeldLock {
	_file: File,
}

pub struct Waiter<'wait> {
	pub cancelled: &'wait dyn Fn() -> bool,
	pub clock: &'wait dyn Clock,
}

impl fmt::Debug for Waiter<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("Waiter").finish_non_exhaustive()
	}
}

pub fn all_acquired<'wait>(
	waiter: &'wait Waiter<'wait>,
	wait_list: Vec<(&'wait File, Duration)>,
) -> Pin<Box<dyn Future<Output = io::Result<LockWait>> + 'wait>> {
	Box::pin(async move {
		for (file, limit) in wait_list {
			match acquired(file, waiter, limit).await {
				Ok(LockWait::Taken) => {}
				outcome => return outcome,
			}
		}
		Ok(LockWait::Taken)
	})
}

pub fn acquired<'wait>(
	file: &'wait File,
	waiter: &'wait Waiter<'wait>,
	limit: Duration,
) -> Pin<Box<dyn Future<Output = io::Result<LockWait>> + 'wait>> {
	Box::pin(async move {
		let clock = waiter.clock;
		let started = clock.elapsed();
		loop {
			match attempt(file) {
				Ok(LockWait::Held) if (waiter.cancelled)() => return Ok(LockWait::Cancelled),
				Ok(LockWait::Held) if clock.elapsed().saturating_sub(started) < limit => {
					clock.sleep(POLL).await;
				}
				outcome => return outcome,
			}
		}
	})
}

pub fn locked<'wait>(
	lock: &'wait Path,
	waiter: &'wait Waiter<'wait>,
	limit: Duration,
) -> Pin<Box<dyn Future<Output = io::Result<HeldLock>> + 'wait>> {
	Box::pin(async move {
		if let Some(parent) = lock.parent() {
			fs::create_dir_all(parent)?;
		}
		let file = File::options()
			.append(true)
			.create(true)
			.mode(PRIVATE_FILE_MODE)
			.open(lock)?;
		acquired(&file, waiter, limit)
			.await
			.map_or_else(Err, |wait| held_lock(wait, file))
	})
}

fn attempt(file: &File) -> io::Result<LockWait> {
	flock(file, FlockOperation::NonBlockingLockExclusive)
		.map_or_else(held, |()| Ok(LockWait::Taken))
}

pub(crate) fn held(errno: Errno) -> io::Result<LockWait> {
	if errno == Errno::WOULDBLOCK {
		Ok(LockWait::Held)
	} else {
		Err(io::Error::from(errno))
	}
}

fn held_lock(wait: LockWait, file: File) -> io::Result<HeldLock> {
	match wait {
		LockWait::Taken => Ok(HeldLock { _file: file }),
		LockWait::Held => Err(io::Error::from(io::ErrorKind::TimedOut)),
		LockWait::Cancelled => Err(io::Error::from(io::ErrorKind::Interrupted)),
	}
}
