use super::decode_error::DecodeError;
use super::record::Record;

pub fn decode(line: &str) -> Result<Record, DecodeError> {
	serde_json::from_str(line).map_err(DecodeError::new)
}

#[must_use]
pub fn encode(record: &Record) -> String {
	serde_json::to_string(record).unwrap_or_default()
}

pub(crate) fn encode_line_into(record: &Record, buffer: &mut Vec<u8>) {
	serde_json::to_writer(&mut *buffer, record).unwrap_or_default();
	buffer.push(b'\n');
}
