use ui::test_support::run_input::at;
use ui::{Event, Record, RunHeader, TaskId, label};

pub(crate) fn run_started(schema: u32) -> Record {
	Record {
		seq: 0,
		at: at(0),
		task: None,
		event: Event::RunStarted(RunHeader {
			schema,
			process: label!("exec"),
			argv: vec!["demo".to_owned(), "exec".to_owned()],
			cwd: "~".to_owned(),
			pid: 4242,
			version: "0.1.0".to_owned(),
			size: None,
			scope: None,
		}),
	}
}

pub(crate) fn seq_where(record_list: &[Record], found: impl Fn(&Record) -> bool) -> u64 {
	record_list
		.iter()
		.find(|record| found(record))
		.map(|record| record.seq)
		.unwrap()
}

pub(crate) fn first_seq(record_list: &[Record], id: TaskId) -> u64 {
	seq_where(record_list, |record| record.task == Some(id))
}

pub(crate) fn finished_seq(record_list: &[Record], id: TaskId) -> u64 {
	seq_where(record_list, |record| {
		record.task == Some(id)
			&& matches!(
				record.event,
				Event::TaskFinished {
					duration_ms: _duration_ms,
					exit: _exit,
					outcome: _outcome,
				}
			)
	})
}
