use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportDiagnostic {
	pub line: Option<u32>,
	pub message: String,
	pub path: Option<String>,
}
