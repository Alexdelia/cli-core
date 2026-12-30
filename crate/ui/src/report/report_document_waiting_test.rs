use std::collections::BTreeMap;

use serde_json::json;

use super::{ReportDocument, ReportEntry, ReportOutcome};

fn entry(name: &str, outcome: ReportOutcome) -> ReportEntry {
	ReportEntry {
		extra: BTreeMap::new(),
		failing: Vec::new(),
		log: None,
		name: name.to_owned(),
		outcome,
		took_ms: Some(4),
		untouched: Vec::new(),
	}
}

#[test]
fn waiting_entry_is_counted_and_not_executed() {
	let entry_list = vec![
		entry("test", ReportOutcome::Waiting),
		entry("typos", ReportOutcome::Passed),
	];
	let json = ReportDocument::new(entry_list, false).to_json(false);
	assert_eq!(json["waiting"], 1_u64);
	assert_eq!(json["executed"]["total"], 1_u64);
	assert_eq!(json["skipped"], 0_u64);
	assert_eq!(
		json["check"][0],
		json!({
			"failing": [],
			"log": null,
			"name": "test",
			"passed": false,
			"status": "waiting",
			"took_ms": null,
		})
	);
}

#[test]
fn document_without_a_waiting_entry_names_no_count_of_them() {
	let entry_list = vec![entry("typos", ReportOutcome::Passed)];
	let json = ReportDocument::new(entry_list, true).to_json(true);
	assert_eq!(json.get("waiting"), None);
}
