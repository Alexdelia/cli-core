use lockfile::LockFile;

#[derive(Debug)]
pub struct PortGuard {
	lock: Option<LockFile>,
	port: u16,
}

impl PortGuard {
	pub(super) const fn new(port: u16, lock: LockFile) -> Self {
		Self {
			lock: Some(lock),
			port,
		}
	}

	#[must_use]
	pub const fn port(&self) -> u16 {
		self.port
	}

	pub fn release(mut self) {
		drop(self.lock.take());
	}
}

impl Drop for PortGuard {
	fn drop(&mut self) {
		drop(self.lock.take());
	}
}
