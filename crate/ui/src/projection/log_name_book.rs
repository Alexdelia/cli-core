use std::collections::{HashMap, HashSet};

use crate::resource::Label;
use crate::run_file_name::RUN_LOG;

#[derive(Clone, Debug)]
pub(super) struct LogNameBook {
	last_attempt_by_label: HashMap<String, u32>,
	used_set: HashSet<String>,
}

impl LogNameBook {
	pub(super) fn free(&mut self, label: &Label) -> String {
		let attempt = self
			.last_attempt_by_label
			.entry(label.as_str().to_owned())
			.or_insert(0);
		loop {
			*attempt = attempt.saturating_add(1);
			let name = log_name(label, *attempt);
			if self.used_set.insert(name.clone()) {
				return name;
			}
		}
	}

	pub(super) fn new() -> Self {
		Self {
			last_attempt_by_label: HashMap::new(),
			used_set: HashSet::from([RUN_LOG.to_owned()]),
		}
	}
}

fn log_name(label: &Label, attempt: u32) -> String {
	if attempt == 1 {
		format!("{}.log", label.as_str())
	} else {
		format!("{}-{attempt}.log", label.as_str())
	}
}
