use std::path::PathBuf;

use jiff::Timestamp;

use crate::{FlightRun, Key, KeyEncoder};

const NOW_SECOND: i64 = 2_000_000_000;

pub(crate) const NOW: Timestamp = Timestamp::constant(NOW_SECOND, 0);

pub(crate) fn sample_key(name: &str) -> Key {
	let mut encoder = KeyEncoder::new("sample", 1);
	encoder.push_text(name);
	encoder.key()
}

pub(crate) fn sample_run(label: &str) -> FlightRun {
	FlightRun {
		label: label.to_owned(),
		pid: 42,
		run_dir: PathBuf::from("/run/demo").join(label),
		started: NOW,
	}
}
