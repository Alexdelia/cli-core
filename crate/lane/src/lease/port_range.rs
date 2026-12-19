use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PortRange {
	pub end: u16,
	pub start: u16,
}

impl PortRange {
	#[must_use]
	pub const fn contains(&self, port: u16) -> bool {
		port >= self.start && port <= self.end
	}

	#[must_use]
	pub const fn is_empty(&self) -> bool {
		self.start > self.end
	}

	#[must_use]
	pub fn len(&self) -> u32 {
		if self.start > self.end {
			0
		} else {
			u32::from(self.end.saturating_sub(self.start)).saturating_add(1)
		}
	}

	#[must_use]
	pub const fn new(start: u16, end: u16) -> Self {
		Self { end, start }
	}

	#[must_use]
	pub const fn overlaps(&self, other: &Self) -> bool {
		self.start <= other.end && other.start <= self.end
	}
}

impl fmt::Display for PortRange {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{start}-{end}", start = self.start, end = self.end)
	}
}
