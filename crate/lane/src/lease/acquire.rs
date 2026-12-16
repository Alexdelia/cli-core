use std::path::Path;
use std::time::Duration;

use clock::Clock;
use futures::future::LocalBoxFuture;
use lockfile::LockFile;

use super::lease_directory::{Directory, ensure_private_dir};
use super::lease_error::Failure;
use super::lease_file::{FileLease, SharedLease};
use super::lease_holder::Holder;
use super::stale_reclaim::reclaim_stale;

const POLL: Duration = Duration::from_millis(100);

pub(super) fn acquire<'acquire>(
	directory: &'acquire Directory,
	key: &'acquire str,
	holder: &'acquire Holder,
	clock: &'acquire dyn Clock,
	cancelled: &'acquire dyn Fn() -> bool,
) -> LocalBoxFuture<'acquire, Result<FileLease, Failure>> {
	Box::pin(async move {
		loop {
			match try_acquire(directory, key, holder) {
				Ok(lease) => return Ok(lease),
				Err(Failure::Held {
					holder: active_holder,
					key: active_key,
				}) => {
					drop(active_holder);
					drop(active_key);
				}
				Err(error) => return Err(error),
			}
			if cancelled() {
				return Err(Failure::Cancelled);
			}
			clock.sleep(POLL).await;
		}
	})
}

fn prepare_parent(path: &Path) -> Result<(), Failure> {
	if let Some(parent) = path.parent() {
		ensure_private_dir(parent)?;
	}
	Ok(())
}

pub(super) fn shared(directory: &Directory, key: &str) -> Result<SharedLease, Failure> {
	let path = directory.path(key)?;
	prepare_parent(&path)?;
	let lock = LockFile::shared(&path).map_err(Failure::io_at(&path))?;
	Ok(SharedLease::new(lock))
}

pub(super) fn try_acquire(
	directory: &Directory,
	key: &str,
	holder: &Holder,
) -> Result<FileLease, Failure> {
	let path = directory.path(key)?;
	prepare_parent(&path)?;
	let _reclaimed = reclaim_stale(&path)?;
	let Some(lock) = LockFile::try_exclusive(&path).map_err(Failure::io_at(&path))? else {
		let active_holder = directory.holder(key)?;
		return Err(Failure::Held {
			holder: active_holder,
			key: key.to_owned(),
		});
	};
	lock.rewrite(holder.encode().as_bytes())
		.map_err(Failure::io_at(&path))?;
	Ok(FileLease::new(path, lock, holder.clone()))
}

pub(super) fn try_shared(directory: &Directory, key: &str) -> Result<Option<SharedLease>, Failure> {
	let path = directory.path(key)?;
	prepare_parent(&path)?;
	let lock = LockFile::try_shared(&path).map_err(Failure::io_at(&path))?;
	Ok(lock.map(SharedLease::new))
}
