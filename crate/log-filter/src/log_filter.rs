use proc::{Targets, default_log_filter};
use ui::{Notice, prose, resource};

const DEFAULT_LOG_FILTER: &str = "debug";

#[derive(Clone, Debug)]
pub struct LogFilter {
	target_filter: Targets,
	warning: Option<Notice>,
}

impl Default for LogFilter {
	fn default() -> Self {
		Self {
			target_filter: default_log_filter(),
			warning: None,
		}
	}
}

impl LogFilter {
	fn invalid(variable: &str, text: &str) -> Self {
		Self {
			target_filter: default_log_filter(),
			warning: Some(Notice::from(prose!(
				"{} is not a log filter, {} applies",
				resource::env(variable, text),
				resource::env(variable, DEFAULT_LOG_FILTER)
			))),
		}
	}

	#[must_use]
	pub fn parse(variable: &str, value: Option<&str>) -> Self {
		value.map_or_else(Self::default, |text| {
			text.parse().map_or_else(
				|_| Self::invalid(variable, text),
				|target_filter| Self {
					target_filter,
					warning: None,
				},
			)
		})
	}

	#[must_use]
	pub fn target_filter(&self) -> Targets {
		self.target_filter.clone()
	}

	#[must_use]
	pub fn warning(&self) -> Option<Notice> {
		self.warning.clone()
	}
}
