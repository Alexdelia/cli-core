#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Screen {
	Interactive,
	Pipe,
	Terminal,
}
