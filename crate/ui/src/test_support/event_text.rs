use crate::event::{Record, encode};

pub(crate) fn event_text(record_list: &[Record]) -> String {
	let mut text = String::new();
	for record in record_list {
		text.push_str(&encode(record));
		text.push('\n');
	}
	text
}
