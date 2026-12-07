#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Interaction {
	Attached,
	Passthrough,
	Recorded,
}
