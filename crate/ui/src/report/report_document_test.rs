use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{ReportDiagnostic, ReportDocument, ReportEntry, ReportOutcome};

fn diagnostic(path: &str, line: u32, message: &str) -> ReportDiagnostic {
	ReportDiagnostic {
		path: Some(path.to_owned()),
		line: Some(line),
		message: message.to_owned(),
	}
}

fn entry(
	name: &str,
	outcome: ReportOutcome,
	failing: Vec<ReportDiagnostic>,
	untouched: Vec<ReportDiagnostic>,
	took_ms: Option<u64>,
	log: Option<&str>,
) -> ReportEntry {
	ReportEntry {
		extra: BTreeMap::new(),
		name: name.to_owned(),
		outcome,
		failing,
		untouched,
		took_ms,
		log: log.map(str::to_owned),
	}
}

#[test]
fn default_json_hides_untouched_and_keeps_exact_keys() {
	let document = ReportDocument::new(
		vec![entry(
			"typos",
			ReportOutcome::Passed,
			Vec::new(),
			vec![diagnostic("old.md", 2, "typo")],
			Some(511),
			None,
		)],
		true,
	);
	assert_eq!(
		document.to_json(false),
		json!({
			"passed": true,
			"executed": { "passed": 1_u64, "failed": 0_u64, "total": 1_u64 },
			"cached": 0_u64,
			"skipped": 0_u64,
			"check": [{
				"name": "typos",
				"status": "passed",
				"passed": true,
				"failing": [],
				"took_ms": 511_u64,
				"log": null,
			}],
		})
	);
}

#[test]
fn all_json_adds_full_untouched_arrays() {
	let document = ReportDocument::new(
		vec![entry(
			"python-lint",
			ReportOutcome::Passed,
			Vec::new(),
			vec![
				diagnostic("old.py", 1, "first"),
				diagnostic("old.py", 2, "second"),
			],
			Some(8),
			None,
		)],
		true,
	);
	assert_eq!(
		document.to_json(true)["check"][0]["untouched"],
		json!([
			{ "path": "old.py", "line": 1_u32, "message": "first" },
			{ "path": "old.py", "line": 2_u32, "message": "second" },
		])
	);
}

#[test]
fn failing_diagnostics_are_never_truncated() {
	let failing: Vec<ReportDiagnostic> = (1..=40)
		.map(|line| diagnostic("a.py", line, "bad"))
		.collect();
	let document = ReportDocument::new(
		vec![entry(
			"python-lint",
			ReportOutcome::Failed,
			failing,
			Vec::new(),
			Some(10),
			Some("/run/a.log"),
		)],
		false,
	);
	let check = &document.to_json(false)["check"][0];
	assert_eq!(check["status"], "failed");
	assert_eq!(check["passed"], false);
	assert_eq!(check["failing"].as_array().unwrap().len(), 40);
	assert_eq!(check["log"], "/run/a.log");
	let top = document.to_json(false);
	assert_eq!(top["passed"], false);
	assert_eq!(
		top["executed"],
		json!({ "passed": 0_u64, "failed": 1_u64, "total": 1_u64 })
	);
}

#[test]
fn statuses_passed_flag_and_null_fields_follow_outcome() {
	let document = ReportDocument::new(
		vec![
			entry(
				"cache",
				ReportOutcome::Cached,
				Vec::new(),
				Vec::new(),
				Some(99),
				Some("/run/cache.log"),
			),
			entry(
				"skip",
				ReportOutcome::Skipped,
				Vec::new(),
				Vec::new(),
				Some(99),
				None,
			),
		],
		true,
	);
	let json = document.to_json(false);
	assert_eq!(json["check"][0]["status"], "cached");
	assert_eq!(json["check"][0]["passed"], true);
	assert_eq!(json["check"][0]["took_ms"], json!(null));
	assert_eq!(json["check"][1]["status"], "skipped");
	assert_eq!(json["check"][1]["passed"], false);
	assert_eq!(json["check"][1]["took_ms"], json!(null));
	assert_eq!(
		json["executed"],
		json!({ "passed": 0_u64, "failed": 0_u64, "total": 0_u64 })
	);
	assert_eq!(json["cached"], 1_u64);
	assert_eq!(json["skipped"], 1_u64);
}

#[test]
fn all_cached_has_true_passed_and_zero_executed() {
	let document = ReportDocument::new(
		vec![entry(
			"clippy",
			ReportOutcome::Cached,
			Vec::new(),
			Vec::new(),
			None,
			None,
		)],
		true,
	);
	let json = document.to_json(false);
	assert_eq!(json["passed"], true);
	assert_eq!(
		json["executed"],
		json!({ "passed": 0_u64, "failed": 0_u64, "total": 0_u64 })
	);
	assert_eq!(json["cached"], 1_u64);
	assert_eq!(json["skipped"], 0_u64);
}

#[test]
fn caller_order_is_preserved_and_false_passed_is_kept() {
	let document = ReportDocument::new(
		vec![
			entry(
				"z",
				ReportOutcome::Passed,
				Vec::new(),
				Vec::new(),
				Some(1),
				None,
			),
			entry(
				"a",
				ReportOutcome::Failed,
				Vec::new(),
				Vec::new(),
				Some(2),
				None,
			),
		],
		false,
	);
	let json = document.to_json(false);
	assert_eq!(json["check"][0]["name"], "z");
	assert_eq!(json["check"][1]["name"], "a");
	assert_eq!(json["passed"], false);
}

#[test]
fn extra_is_flattened_into_entry_json_and_empty_map_preserves_bytes() {
	let plain = ReportDocument::new(
		vec![entry(
			"api-test",
			ReportOutcome::Passed,
			Vec::new(),
			Vec::new(),
			Some(3),
			None,
		)],
		true,
	);
	let mut extra_entry = entry(
		"api-test",
		ReportOutcome::Passed,
		Vec::new(),
		Vec::new(),
		Some(3),
		None,
	);
	let _inserted = extra_entry.extra.insert(
		"api_test".to_owned(),
		json!({
			"selected": 2_u64,
			"failed": 0_u64,
			"failing": [],
		}),
	);
	let extended = ReportDocument::new(vec![extra_entry], true);
	let plain_json = plain.to_json(false);
	let extended_json = extended.to_json(false);
	assert_eq!(
		serde_json::to_string(&plain_json).unwrap(),
		r#"{"cached":0,"check":[{"failing":[],"log":null,"name":"api-test","passed":true,"status":"passed","took_ms":3}],"executed":{"failed":0,"passed":1,"total":1},"passed":true,"skipped":0}"#
	);
	assert_eq!(
		serde_json::to_value(&extended_json["check"][0]["api_test"]).unwrap(),
		json!({
			"selected": 2_u64,
			"failed": 0_u64,
			"failing": [],
		})
	);
	for key in ["failing", "log", "name", "passed", "status", "took_ms"] {
		assert_eq!(extended_json["check"][0][key], plain_json["check"][0][key]);
	}
	let all_json = extended.to_json(true);
	assert_eq!(all_json["check"][0]["api_test"]["failing"], json!([]));
	assert_eq!(all_json["check"][0]["untouched"], json!([]));
}

#[test]
fn extra_never_replaces_a_core_field() {
	let mut clashing = entry(
		"api-test",
		ReportOutcome::Passed,
		Vec::new(),
		Vec::new(),
		Some(3),
		None,
	);
	for key in ["status", "name"] {
		let _inserted = clashing.extra.insert(key.to_owned(), json!("forged"));
	}
	let json = ReportDocument::new(vec![clashing], true).to_json(false);
	assert_eq!(json["check"][0]["status"], "passed");
	assert_eq!(json["check"][0]["name"], "api-test");
}

#[test]
fn extra_values_stay_attached_when_all_lifts_untouched() {
	let mut extended_entry = entry(
		"api-test",
		ReportOutcome::Failed,
		Vec::new(),
		Vec::new(),
		Some(8),
		Some("/run/api.log"),
	);
	let _inserted = extended_entry
		.extra
		.insert("api_test".to_owned(), json!({"failing": [{"name": "a"}]}));
	let document = ReportDocument::new(vec![extended_entry], false);
	let check: &Value = &document.to_json(true)["check"][0];
	assert_eq!(check["log"], "/run/api.log");
	assert_eq!(check["api_test"]["failing"][0]["name"], "a");
}
