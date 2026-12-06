#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkEnd {
	Failed,
	Passed,
	Stopped,
}
