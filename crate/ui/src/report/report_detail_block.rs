use serde::{Deserialize, Serialize};

use crate::Fragment;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportDetailBlock {
	pub content_line_list: Vec<Vec<Fragment>>,
	pub header: Fragment,
	pub location: Option<String>,
}

impl ReportDetailBlock {
	#[must_use]
	pub fn new<Header>(
		header: Header,
		location: Option<String>,
		content_line_list: Vec<Vec<Fragment>>,
	) -> Self
	where
		Header: Into<Fragment>,
	{
		Self {
			content_line_list,
			header: header.into(),
			location,
		}
	}
}
