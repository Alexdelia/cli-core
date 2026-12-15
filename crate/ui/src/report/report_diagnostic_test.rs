use serde_json::json;

use super::ReportDiagnostic;

#[test]
fn diagnostic_serializes_path_line_message_keys() {
	let diagnostic = ReportDiagnostic {
		line: Some(2),
		message: "bad".to_owned(),
		path: Some("a.py".to_owned()),
	};
	assert_eq!(
		serde_json::to_value(diagnostic).unwrap(),
		json!({ "path": "a.py", "line": 2_u32, "message": "bad" })
	);
}

#[test]
fn missing_path_and_line_serialize_as_null() {
	let diagnostic = ReportDiagnostic {
		line: None,
		message: "bad".to_owned(),
		path: None,
	};
	assert_eq!(
		serde_json::to_value(diagnostic).unwrap(),
		json!({ "path": null, "line": null, "message": "bad" })
	);
}
