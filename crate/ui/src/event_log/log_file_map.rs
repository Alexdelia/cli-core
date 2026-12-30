use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

use super::fused_writer::FusedWriter;
use crate::event::TaskId;
use crate::projection::Sink;

#[derive(Default)]
pub(super) struct LogFileMap {
	failure: Option<io::Error>,
	file_map: HashMap<Sink, FusedWriter<File>>,
}

impl LogFileMap {
	pub(super) fn append(&mut self, sink: Sink, path: &Path, text: &str) {
		let file = self.file_map.entry(sink).or_insert_with(|| {
			let opened = OpenOptions::new().create(true).append(true).open(path);
			opened.map_or_else(
				|error| {
					self.failure = Some(error);
					FusedWriter::blown()
				},
				FusedWriter::new,
			)
		});
		let write_failure = file.write(text.as_bytes()).err();
		self.failure = write_failure.or_else(|| self.failure.take());
	}

	pub(super) fn flush(&mut self) {
		let flush_failure = self
			.file_map
			.values_mut()
			.filter_map(|file| file.flush().err())
			.last();
		self.failure = flush_failure.or_else(|| self.failure.take());
	}

	pub(super) fn flush_log(&mut self, sink: Sink) {
		let flush_failure = self
			.file_map
			.get_mut(&sink)
			.and_then(|file| file.flush().err());
		self.failure = flush_failure.or_else(|| self.failure.take());
	}

	pub(super) fn is_lost(&self, sink: Sink) -> bool {
		self.file_map.get(&sink).is_some_and(FusedWriter::is_blown)
	}

	pub(super) fn lost_task_list(&self) -> Vec<TaskId> {
		self.file_map
			.iter()
			.filter(|&(_, file)| file.is_blown())
			.filter_map(|(sink, _)| sink.task())
			.collect()
	}

	pub(super) const fn take_failure(&mut self) -> Option<io::Error> {
		self.failure.take()
	}
}
