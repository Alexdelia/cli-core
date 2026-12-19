use std::time::Duration;

use super::{ReportProgress, ReportProgressRow, ReportRate};
use crate::{label, resource};

#[test]
fn progress_counts_rate_eta_and_rows_stay_generic() {
	let mut progress = ReportProgress::new(4);
	assert_eq!(progress.total, 4);
	assert_eq!(progress.finished, 0);
	assert_eq!(progress.failed, 0);
	assert_eq!(progress.passed(), 0);
	assert!(progress.invariant_holds());
	assert_eq!(progress.rate, None);
	assert_eq!(progress.eta, None);

	progress.active_row_list.push(ReportProgressRow::active(
		resource::label(label!("batch")),
		Some(1),
		Some(2),
		Duration::from_secs(1),
	));
	progress.wait_row_list.push(ReportProgressRow::waiting(
		resource::label(label!("database")),
		Duration::from_secs(1),
	));
	progress.elapsed = Duration::from_secs(2);
	progress.finished = 2;
	progress.failed = 1;
	progress.rate = Some(ReportRate::new(1.0, "tests/s"));
	progress.eta = Some(Duration::from_secs(3));

	assert_eq!(progress.passed(), 1);
	assert!(progress.invariant_holds());
	assert_eq!(progress.active_row_list.len(), 1);
	assert_eq!(progress.wait_row_list.len(), 1);
	let rate = progress.rate.as_ref().unwrap();
	assert_eq!(rate.unit(), "tests/s");
	assert!((rate.value() - 1.0).abs() < f64::EPSILON);

	progress.finished = 5;
	assert!(!progress.invariant_holds());
	progress.finished = 1;
	progress.failed = 2;
	assert!(!progress.invariant_holds());
}
