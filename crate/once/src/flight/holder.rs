use std::fs::File;
use std::io;

use super::FlightRun;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FlightHolder {
	Named(FlightRun),
	Unnamed,
}

impl FlightHolder {
	pub(super) fn read(file: File) -> Self {
		io::read_to_string(file)
			.ok()
			.and_then(|text| serde_json::from_str(&text).ok())
			.map_or(Self::Unnamed, Self::Named)
	}
}
