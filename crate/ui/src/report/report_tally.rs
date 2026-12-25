#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReportTally {
	Every,
	#[default]
	Executed,
}
