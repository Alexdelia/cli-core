use ui::{ReportConfig, ReportShown, ReportTally};

use crate::{ReportSelector, View};

pub(crate) fn past_run_config() -> ReportConfig {
	ReportConfig {
		tally: ReportTally::Every,
		..ReportConfig::default()
	}
}

pub(crate) fn view_config(
	view: View,
	selector: ReportSelector,
	report: ReportConfig,
) -> ReportConfig {
	match view {
		View::Replay => {
			let verbose = ReportSelector {
				verbose: true,
				..selector
			};
			widened(verbose, past_run_config())
		}
		View::Report => widened(selector, report),
	}
}

const fn widened(selector: ReportSelector, report: ReportConfig) -> ReportConfig {
	ReportConfig {
		all: report.all || selector.all,
		shown: if selector.all || selector.verbose {
			ReportShown::Every
		} else {
			report.shown
		},
		verbose: report.verbose || selector.verbose,
		..report
	}
}
