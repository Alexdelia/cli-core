#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Drained {
	Chunk,
	End,
}
