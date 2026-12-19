use std::time::Duration;

use crate::{ActiveWork, Progress, WaitingWork, rate_per_second};

#[test]
fn progress_tracks_counts_invariant_active_wait_and_unknown_placeholders() {
	let mut progress = Progress::new(4);
	assert_eq!(progress.remaining(), 4);
	assert!(progress.invariant_holds());
	assert!(progress.rate().is_none());
	assert!(progress.eta().is_none());

	progress.set_elapsed(Duration::from_secs(2));
	progress.set_active_work_list(vec![ActiveWork::new(
		"compile",
		Some(1),
		Some(4),
		Duration::from_secs(1),
	)]);
	progress.set_waiting_work_list(vec![WaitingWork::new("queued", Duration::from_secs(1))]);
	assert_eq!(progress.active_work_list()[0].label(), "compile");
	assert_eq!(progress.active_work_list()[0].done(), Some(1));
	assert_eq!(progress.active_work_list()[0].total(), Some(4));
	assert_eq!(
		progress.active_work_list()[0].elapsed(),
		Duration::from_secs(1)
	);
	assert_eq!(progress.waiting_work_list()[0].label(), "queued");
	assert_eq!(
		progress.waiting_work_list()[0].elapsed(),
		Duration::from_secs(1)
	);

	progress.record_finished(true, Duration::from_secs(2));
	assert_eq!(progress.finished(), 1);
	assert_eq!(progress.failed(), 0);
	assert_eq!(progress.elapsed(), Duration::from_secs(2));
	let rate = progress.rate().expect("rate after sample");
	assert!((rate.value() - 0.5).abs() < 1e-9_f64);
	assert_eq!(rate.unit(), "unit/s");
	assert_eq!(progress.eta(), Some(Duration::from_secs(6)));

	progress.record_finished(false, Duration::from_secs(4));
	assert_eq!(progress.finished(), 2);
	assert_eq!(progress.failed(), 1);
	assert!(progress.invariant_holds());
	assert_eq!(progress.eta(), Some(Duration::from_secs(4)));
}

#[test]
fn progress_marks_complete_and_rejects_invalid_invariant() {
	let mut progress = Progress::new(1);
	progress.record_finished(true, Duration::from_secs(1));
	assert_eq!(progress.remaining(), 0);
	assert_eq!(progress.eta(), Some(Duration::ZERO));
	progress.record_finished(true, Duration::from_secs(2));
	assert!(!progress.invariant_holds());
}

#[test]
fn a_rate_past_the_counter_range_is_unknown() {
	assert_eq!(rate_per_second(usize::MAX, Duration::from_secs(1)), None);
}
