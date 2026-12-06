use serde::de::Error as _;
use serde::{Deserialize as _, Deserializer};

pub const SCHEMA: u32 = 3;
pub const SUPPORTED_SCHEMA_LIST: [u32; 1] = [3];

pub(super) fn readable_schema<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
	D: Deserializer<'de>,
{
	let schema = u32::deserialize(deserializer)?;
	if schema < SCHEMA && !SUPPORTED_SCHEMA_LIST.contains(&schema) {
		Err(D::Error::custom(format!(
			"unsupported schema {schema}, this version reads schema {SCHEMA}"
		)))
	} else {
		Ok(schema)
	}
}
