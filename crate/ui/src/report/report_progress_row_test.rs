use std::time::Duration;

use super::ReportProgressRow;
use crate::{label, resource};

#[test]
fn active_row_keeps_optional_count_and_elapsed() {
	let row = ReportProgressRow::active(
		resource::label(label!("patient")),
		Some(3),
		Some(10),
		Duration::from_secs(7),
	);
	assert_eq!(row.done, Some(3));
	assert_eq!(row.total, Some(10));
	assert_eq!(row.elapsed, Duration::from_secs(7));

	let uncounted = ReportProgressRow::active(
		resource::label(label!("build")),
		None,
		None,
		Duration::from_millis(500),
	);
	assert_eq!(uncounted.done, None);
	assert_eq!(uncounted.total, None);
}

#[test]
fn waiting_row_has_no_count() {
	let row =
		ReportProgressRow::waiting(resource::label(label!("database")), Duration::from_secs(2));
	assert_eq!(row.done, None);
	assert_eq!(row.total, None);
	assert_eq!(row.elapsed, Duration::from_secs(2));
}
