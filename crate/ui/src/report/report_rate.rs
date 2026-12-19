use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReportRate {
	pub unit: String,
	pub value: f64,
}

impl ReportRate {
	#[must_use]
	pub fn new<Unit>(value: f64, unit: Unit) -> Self
	where
		Unit: Into<String>,
	{
		Self {
			unit: unit.into(),
			value,
		}
	}

	#[must_use]
	pub fn unit(&self) -> &str {
		&self.unit
	}

	#[must_use]
	pub const fn value(&self) -> f64 {
		self.value
	}
}

impl PartialEq for ReportRate {
	fn eq(&self, other: &Self) -> bool {
		self.unit == other.unit && self.value.to_bits() == other.value.to_bits()
	}
}

impl Eq for ReportRate {}
