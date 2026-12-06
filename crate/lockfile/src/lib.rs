mod flock_call;
mod lock_file;
#[cfg(test)]
mod lock_file_test;
mod lock_wait;
#[cfg(test)]
mod lock_wait_test;
#[cfg(test)]
mod test_support;

pub use flock_call::{FlockCall, SystemFlock};
pub use lock_file::{LockFile, OpenMode, open_lock};
pub use lock_wait::{HeldLock, LockWait, Waiter, acquired, all_acquired, locked};
