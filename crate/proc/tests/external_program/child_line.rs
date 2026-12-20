use std::time::Duration;

use ui::ChildLine;

pub(crate) const WELL_UNDER_GRACE: Duration = Duration::from_secs(2);

pub(crate) fn line(text: &str) -> ChildLine {
	ChildLine::new(text)
}
