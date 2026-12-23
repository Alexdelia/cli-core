#![cfg(feature = "report")]

use clap::error::ErrorKind;
use clap::{Args as _, Command, FromArgMatches as _};

use crate::{ReportSelector, RunSelector};

fn parsed(word_list: &[&str]) -> Result<ReportSelector, ErrorKind> {
	RunSelector::augment_args(Command::new("report"))
		.try_get_matches_from(word_list)
		.map(|matches| RunSelector::from_arg_matches(&matches).unwrap().report)
		.map_err(|error| error.kind())
}

#[test]
fn all_and_verbose_are_read_and_off_by_default() {
	assert_eq!(parsed(&["report"]), Ok(ReportSelector::default()));
	assert_eq!(
		parsed(&["report", "--all"]),
		Ok(ReportSelector {
			all: true,
			verbose: false,
		})
	);
	assert_eq!(
		parsed(&["report", "latest", "--verbose"]),
		Ok(ReportSelector {
			all: false,
			verbose: true,
		})
	);
}

#[test]
fn all_or_verbose_with_list_is_usage_error() {
	for flag in ["--all", "--verbose"] {
		assert_eq!(
			parsed(&["report", "--list", flag]),
			Err(ErrorKind::ArgumentConflict),
			"{flag}"
		);
	}
}
