use ui::{Event, Level, Record};

#[must_use]
pub fn debug_list(record_list: &[Record]) -> Vec<(String, String)> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::Debug {
				level: _level,
				message,
				target,
			} = record.event.clone()
			{
				Some((target, message))
			} else {
				None
			}
		})
		.collect()
}

#[must_use]
pub fn debug_message_list(record_list: &[Record]) -> Vec<String> {
	debug_list(record_list)
		.into_iter()
		.map(|(_, message)| message)
		.collect()
}

#[must_use]
pub fn debug_level_list(record_list: &[Record]) -> Vec<Level> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::Debug {
				level,
				message: _message,
				target: _target,
			} = record.event.clone()
			{
				Some(level)
			} else {
				None
			}
		})
		.collect()
}
