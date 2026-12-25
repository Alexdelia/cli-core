#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReportStream {
	#[default]
	Split,
	Stdout,
}
