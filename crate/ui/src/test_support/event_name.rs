use std::path::Path;

use super::recorded::recorded;
use crate::event::Event;

pub(crate) fn event_name(event: &Event) -> String {
	let value = serde_json::to_value(event).unwrap();
	value.as_str().map_or_else(
		|| value.as_object().unwrap().keys().next().unwrap().clone(),
		str::to_owned,
	)
}

pub(crate) fn event_name_list(run_dir: &Path) -> Vec<String> {
	recorded(run_dir)
		.unwrap()
		.iter()
		.map(|record| event_name(&record.event))
		.collect()
}
