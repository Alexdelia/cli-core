use super::decode_error::DecodeError;
use super::record::Record;

#[must_use]
pub fn encode(record: &Record) -> String {
	serde_json::to_string(record).unwrap_or_default()
}

pub fn decode(line: &str) -> Result<Record, DecodeError> {
	serde_json::from_str(line).map_err(DecodeError::new)
}
