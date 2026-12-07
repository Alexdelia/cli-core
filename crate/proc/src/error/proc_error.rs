#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProcError {
	Cancelled,
	LogBroken,
	Unrecorded { argv: Vec<String> },
}
