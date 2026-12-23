use std::hash::Hasher;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct KeyHasher {
	half: u64,
}

impl Hasher for KeyHasher {
	fn finish(&self) -> u64 {
		self.half
	}

	fn write(&mut self, bytes: &[u8]) {
		self.half = bytes
			.first_chunk()
			.map_or(0, |half| u64::from_le_bytes(*half));
	}
}
