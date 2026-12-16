use std::collections::BTreeMap;

use serde_json::Value;

use super::{ReportDiagnostic, ReportOutcome};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportEntry {
	pub extra: BTreeMap<String, Value>,
	pub failing: Vec<ReportDiagnostic>,
	pub log: Option<String>,
	pub name: String,
	pub outcome: ReportOutcome,
	pub took_ms: Option<u64>,
	pub untouched: Vec<ReportDiagnostic>,
}
