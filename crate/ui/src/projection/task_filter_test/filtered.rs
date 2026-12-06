use std::path::PathBuf;

use jiff::Timestamp;

use crate::core_theme::THEME;
use crate::event::Record;
use crate::layout::LineShape;
use crate::projection::followed_end::FollowedEnd;
use crate::projection::task_filter::TaskFilter;
use crate::projection::{Append, Projection, Report, Sink};
use crate::serializer::Plain;
use crate::test_support::solo::Solo;

pub(super) fn filter_into(
	started: Timestamp,
	windowed: bool,
	inner: Box<dyn Projection>,
) -> (Solo<TaskFilter>, FollowedEnd) {
	let end = FollowedEnd::default();
	let filter = TaskFilter::new(
		"build-api",
		started,
		PathBuf::from("/run"),
		windowed,
		inner,
		end.clone(),
	);
	(Solo::new(filter), end)
}

pub(super) fn filter(started: Timestamp) -> (Solo<TaskFilter>, FollowedEnd) {
	filter_into(
		started,
		false,
		Box::new(Report::over(Append::new(
			Box::new(Plain::new(&THEME)),
			true,
			Sink::Stdout,
			LineShape::Log,
		))),
	)
}

pub(super) fn shown(filter: &mut Solo<TaskFilter>, record_list: &[Record]) -> Vec<(Sink, String)> {
	record_list
		.iter()
		.flat_map(|record| filter.apply(record).0)
		.collect()
}
