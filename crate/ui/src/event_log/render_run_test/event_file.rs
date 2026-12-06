use std::fs;
use std::path::Path;

pub(super) fn write_event_file(dir: &Path, line_list: &[String]) {
	fs::write(
		dir.join("events.jsonl"),
		format!("{}\n", line_list.join("\n")),
	)
	.unwrap();
}
