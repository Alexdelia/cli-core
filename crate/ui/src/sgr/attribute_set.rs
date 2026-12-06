use super::attribute::Attribute;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct AttributeSet(u8);

impl AttributeSet {
	pub(super) const fn contains(self, attribute: Attribute) -> bool {
		self.0 & attribute.bit() != 0
	}

	pub(super) const fn insert(&mut self, attribute: Attribute) {
		self.0 |= attribute.bit();
	}

	pub(super) const fn remove(&mut self, attribute: Attribute) {
		self.0 &= !attribute.bit();
	}
}
