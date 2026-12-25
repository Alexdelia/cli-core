use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChildLine(Vec<u8>);

#[derive(Serialize)]
#[serde(untagged)]
enum WireOut<'line> {
	Binary { base64: String },
	Text(&'line str),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum WireIn {
	Binary { base64: String },
	Text(String),
}

impl ChildLine {
	#[must_use]
	pub fn as_bytes(&self) -> &[u8] {
		&self.0
	}

	#[must_use]
	pub fn new<B>(byte_list: B) -> Self
	where
		B: Into<Vec<u8>>,
	{
		Self(byte_list.into())
	}

	pub fn refill(&mut self, byte_list: &[u8]) {
		self.0.clear();
		self.0.extend_from_slice(byte_list);
	}
}

impl<'de> Deserialize<'de> for ChildLine {
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where
		D: Deserializer<'de>,
	{
		match WireIn::deserialize(deserializer)? {
			WireIn::Binary { base64 } => {
				STANDARD.decode(base64).map(Self).map_err(D::Error::custom)
			}
			WireIn::Text(text) => Ok(Self(text.into_bytes())),
		}
	}
}

impl Serialize for ChildLine {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: Serializer,
	{
		str::from_utf8(&self.0)
			.map_or_else(
				|_invalid| WireOut::Binary {
					base64: STANDARD.encode(&self.0),
				},
				WireOut::Text,
			)
			.serialize(serializer)
	}
}
