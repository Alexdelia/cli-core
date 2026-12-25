use ui::{ReportConfig, ReportTally};

use crate::{ReportSelector, View};

pub(crate) fn view_config(view: View, selector: ReportSelector) -> ReportConfig {
	ReportConfig {
		all: selector.all,
		tally: ReportTally::Every,
		verbose: selector.verbose || matches!(view, View::Replay),
		..ReportConfig::default()
	}
}
