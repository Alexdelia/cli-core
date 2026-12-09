#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StderrCapture {
	Apart,
	Discarded,
}
