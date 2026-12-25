#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReportStream {
	Silent,
	#[default]
	Split,
	Stdout,
}
