use std::fs::File;

use super::FlightRun;
use crate::place::read_bounded;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FlightHolder {
	Named(FlightRun),
	Unnamed,
}

impl FlightHolder {
	pub(super) fn read(file: &File) -> Self {
		read_bounded(file)
			.ok()
			.flatten()
			.and_then(|byte_list| serde_json::from_slice(&byte_list).ok())
			.map_or(Self::Unnamed, Self::Named)
	}
}
