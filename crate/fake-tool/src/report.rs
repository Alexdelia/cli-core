use std::time::{Duration, Instant};

pub(crate) struct Report {
	max_write: Duration,
	window: Option<(Instant, Instant)>,
}

impl Report {
	pub(crate) fn json(&self) -> String {
		let elapsed = self
			.window
			.map_or(Duration::ZERO, |(first_start, last_end)| {
				last_end.saturating_duration_since(first_start)
			});
		format!(
			"{{\"elapsed_us\":{},\"max_write_us\":{}}}\n",
			elapsed.as_micros(),
			self.max_write.as_micros()
		)
	}

	pub(crate) const fn new() -> Self {
		Self {
			max_write: Duration::ZERO,
			window: None,
		}
	}

	pub(crate) fn record(&mut self, start: Instant, end: Instant) {
		let first_start = self.window.map_or(start, |(first_start, _)| first_start);
		self.window = Some((first_start, end));
		self.max_write = self.max_write.max(end.saturating_duration_since(start));
	}
}
