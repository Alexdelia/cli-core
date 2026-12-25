use std::io;

use lockfile::LockFile;

use super::FlightRun;

#[derive(Debug)]
#[must_use]
pub struct FlightLead {
	lock: LockFile,
}

impl FlightLead {
	pub(super) fn named(lock: LockFile, run: &FlightRun) -> io::Result<Self> {
		let lead = Self { lock };
		let text = serde_json::to_vec(run).unwrap_or_default();
		lead.lock.rewrite(&text).map(|()| lead)
	}
}

impl Drop for FlightLead {
	fn drop(&mut self) {
		let _: Option<()> = self.lock.rewrite(&[]).ok();
	}
}
