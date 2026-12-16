use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Fragment;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportProgressRow {
	pub done: Option<u64>,
	pub elapsed: Duration,
	pub label: Fragment,
	pub total: Option<u64>,
}

impl ReportProgressRow {
	#[must_use]
	pub fn active<LabelText>(
		label: LabelText,
		done: Option<u64>,
		total: Option<u64>,
		elapsed: Duration,
	) -> Self
	where
		LabelText: Into<Fragment>,
	{
		Self {
			done,
			elapsed,
			label: label.into(),
			total,
		}
	}

	#[must_use]
	pub fn waiting<LabelText>(label: LabelText, elapsed: Duration) -> Self
	where
		LabelText: Into<Fragment>,
	{
		Self {
			done: None,
			elapsed,
			label: label.into(),
			total: None,
		}
	}
}
