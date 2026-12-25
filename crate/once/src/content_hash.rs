use std::fmt;
use std::io::{self, BufRead as _, BufReader, ErrorKind, Read};

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use twox_hash::XxHash3_128;

const HEX_RADIX: u32 = 16;
const READ_BUFFER_BYTE: usize = 0x1_0000;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ContentHash(u128);

impl ContentHash {
	pub(crate) const BYTE_COUNT: usize = 16;

	pub(crate) const fn from_byte_array(byte_array: [u8; Self::BYTE_COUNT]) -> Self {
		Self(u128::from_be_bytes(byte_array))
	}

	#[must_use]
	pub fn of(byte_list: &[u8]) -> Self {
		Self(XxHash3_128::oneshot(byte_list))
	}

	pub(crate) fn of_hasher(hasher: &XxHash3_128) -> Self {
		Self(hasher.finish_128())
	}

	pub fn of_reader<Reader>(reader: Reader) -> io::Result<Self>
	where
		Reader: Read,
	{
		let mut hasher = XxHash3_128::new();
		let mut buffered = BufReader::with_capacity(READ_BUFFER_BYTE, reader);
		loop {
			let read = match buffered.fill_buf() {
				Ok(&[]) => return Ok(Self::of_hasher(&hasher)),
				Ok(chunk) => {
					hasher.write(chunk);
					chunk.len()
				}
				Err(error) if error.kind() == ErrorKind::Interrupted => 0,
				Err(error) => return Err(error),
			};
			buffered.consume(read);
		}
	}

	#[must_use]
	pub fn parse(text: &str) -> Option<Self> {
		u128::from_str_radix(text, HEX_RADIX)
			.ok()
			.map(Self)
			.filter(|hash| hash.to_string() == text)
	}

	pub(crate) const fn to_byte_array(self) -> [u8; Self::BYTE_COUNT] {
		self.0.to_be_bytes()
	}
}

impl fmt::Display for ContentHash {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{hash:032x}", hash = self.0)
	}
}

impl Serialize for ContentHash {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: Serializer,
	{
		serializer.collect_str(self)
	}
}

impl<'de> Deserialize<'de> for ContentHash {
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where
		D: Deserializer<'de>,
	{
		let text = String::deserialize(deserializer)?;
		Self::parse(&text).ok_or_else(|| D::Error::custom("expected 32 lowercase hex digits"))
	}
}
