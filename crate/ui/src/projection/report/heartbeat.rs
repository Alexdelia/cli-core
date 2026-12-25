use jiff::{SignedDuration, Timestamp};

use crate::report::ReportHeartbeat;

const TICK_LATENESS: SignedDuration = SignedDuration::from_secs(1);

#[derive(Clone, Copy, Debug)]
pub(crate) struct Heartbeat {
	beaten: bool,
	held_count: usize,
	past: bool,
	quiet_since: Option<Timestamp>,
	rhythm: Option<ReportHeartbeat>,
}

impl Heartbeat {
	pub(crate) fn beat(&mut self, at: Timestamp) {
		let on_time = self
			.due_at()
			.filter(|due| at.duration_since(*due) < TICK_LATENESS);
		self.beaten = true;
		self.quiet_since = on_time.or(Some(at));
	}

	pub(crate) const fn catch_up(&mut self) {
		self.past = false;
	}

	fn due_at(&self) -> Option<Timestamp> {
		let (rhythm, since) = self.rhythm.zip(self.quiet_since)?;
		let wait = if self.beaten {
			rhythm.every
		} else {
			rhythm.after
		};
		since.checked_add(wait).ok()
	}

	pub(crate) const fn hold(&mut self) {
		self.held_count = self.held_count.saturating_add(1);
	}

	pub(crate) fn is_due(&self, at: Timestamp) -> bool {
		!self.past && self.held_count == 0 && self.due_at().is_some_and(|due| at >= due)
	}

	pub(crate) const fn new(rhythm: Option<ReportHeartbeat>) -> Self {
		Self {
			beaten: false,
			held_count: 0,
			past: false,
			quiet_since: None,
			rhythm,
		}
	}

	pub(crate) fn open(&mut self, at: Timestamp) {
		let _since = self.quiet_since.get_or_insert(at);
	}

	pub(crate) const fn printed(&mut self, at: Timestamp) {
		self.beaten = false;
		self.quiet_since = Some(at);
	}

	pub(crate) const fn release(&mut self, at: Timestamp) {
		self.held_count = self.held_count.saturating_sub(1);
		self.printed(at);
	}

	pub(crate) const fn replayed(self) -> Self {
		Self { past: true, ..self }
	}
}
