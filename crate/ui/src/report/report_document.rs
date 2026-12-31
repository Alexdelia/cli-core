use serde_json::{Value, json};

use super::{ReportEntry, ReportOutcome};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportDocument {
	entry_list: Vec<ReportEntry>,
	passed: bool,
}

impl ReportDocument {
	#[must_use]
	pub const fn new(entry_list: Vec<ReportEntry>, passed: bool) -> Self {
		Self { entry_list, passed }
	}

	#[must_use]
	pub fn to_json(&self, all: bool) -> Value {
		let (passed_count, failed_count) =
			self.entry_list
				.iter()
				.fold((0_u64, 0_u64), |(passed, failed), entry| {
					match entry.outcome {
						ReportOutcome::Passed => (passed.saturating_add(1), failed),
						ReportOutcome::Failed => (passed, failed.saturating_add(1)),
						ReportOutcome::Cached | ReportOutcome::Skipped | ReportOutcome::Waiting => {
							(passed, failed)
						}
					}
				});
		let cached = count_outcome(&self.entry_list, ReportOutcome::Cached);
		let skipped = count_outcome(&self.entry_list, ReportOutcome::Skipped);
		let waiting = count_outcome(&self.entry_list, ReportOutcome::Waiting);
		let check_list: Vec<Value> = self
			.entry_list
			.iter()
			.map(|entry| entry_json(entry, all))
			.collect();
		let mut document = json!({
			"passed": self.passed,
			"executed": {
				"passed": passed_count,
				"failed": failed_count,
				"total": passed_count.saturating_add(failed_count),
			},
			"cached": cached,
			"skipped": skipped,
			"check": check_list,
		});
		if waiting > 0
			&& let Some(object) = document.as_object_mut()
		{
			let _absent = object.insert("waiting".to_owned(), waiting.into());
		}
		document
	}
}

fn count_outcome(entry_list: &[ReportEntry], outcome: ReportOutcome) -> u64 {
	entry_list
		.iter()
		.filter(|entry| entry.outcome == outcome)
		.count()
		.try_into()
		.unwrap_or(u64::MAX)
}

fn entry_json(entry: &ReportEntry, all: bool) -> Value {
	let took_ms = if entry.outcome.executed() {
		entry.took_ms
	} else {
		None
	};
	let mut value = if all {
		json!({
			"name": entry.name.as_str(),
			"status": entry.outcome.status(),
			"passed": entry.outcome.passed(),
			"failing": entry.failing,
			"untouched": entry.untouched,
			"took_ms": took_ms,
			"log": entry.log.as_deref(),
		})
	} else {
		json!({
			"name": entry.name.as_str(),
			"status": entry.outcome.status(),
			"passed": entry.outcome.passed(),
			"failing": entry.failing,
			"took_ms": took_ms,
			"log": entry.log.as_deref(),
		})
	};
	if let Some(object) = value.as_object_mut() {
		for (key, extra) in &entry.extra {
			let _kept = object.entry(key.clone()).or_insert_with(|| extra.clone());
		}
	}
	value
}
