#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProcError {
	Cancelled,
	LogBroken,
	#[cfg(feature = "report")]
	ReportModeRequired,
	Unrecorded {
		argv: Vec<String>,
	},
}
