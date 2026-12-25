use super::StoreSize;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SweepReport {
	pub kept: StoreSize,
	pub removed: StoreSize,
}
