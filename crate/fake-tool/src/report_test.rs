use std::time::{Duration, Instant};

use crate::report::Report;

#[test]
fn empty_report_is_zero() {
	assert_eq!(
		Report::new().json(),
		"{\"elapsed_us\":0,\"max_write_us\":0}\n"
	);
}

#[test]
fn report_spans_first_write_start_to_last_write_end() {
	let origin = Instant::now();
	let mut report = Report::new();
	report.record(origin, origin + Duration::from_micros(3));
	report.record(
		origin + Duration::from_micros(10),
		origin + Duration::from_micros(12),
	);
	assert_eq!(report.json(), "{\"elapsed_us\":12,\"max_write_us\":3}\n");
}
