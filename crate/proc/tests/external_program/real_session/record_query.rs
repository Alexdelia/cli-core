use proc::test_support::debug_record::debug_list;
use ui::{
	ChildExit, ChildLine, EnvOverride, Event, Piece, Plain, Record, Serializer as _, Stream,
	StyledLine, THEME, TaskOutcome, Tone,
};

const RUN_TARGET_LIST: [&str; 2] = ["proc::session::drive", "proc::session::stop_signal"];

pub(crate) fn output_list(record_list: &[Record]) -> Vec<(Stream, ChildLine)> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::TaskOutput { line, stream } = record.event.clone() {
				Some((stream, line))
			} else {
				None
			}
		})
		.collect()
}

pub(crate) fn partial_list(record_list: &[Record]) -> Vec<(Stream, ChildLine)> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::TaskPartial { line, stream } = record.event.clone() {
				Some((stream, line))
			} else {
				None
			}
		})
		.collect()
}

pub(crate) fn started_env_list(record_list: &[Record]) -> Vec<Vec<EnvOverride>> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::TaskStarted {
				command: _command,
				invocation: Some(invocation),
				label: _label,
				transform: _transform,
			} = record.event.clone()
			{
				Some(invocation.env)
			} else {
				None
			}
		})
		.collect()
}

pub(crate) fn finished_with(
	record_list: &[Record],
	wanted_outcome: TaskOutcome,
	wanted_exit: ChildExit,
) -> bool {
	record_list.iter().any(|record| {
		if let Event::TaskFinished {
			duration_ms: _duration_ms,
			exit: Some(exit),
			outcome,
		} = record.event.clone()
		{
			outcome == wanted_outcome && exit == wanted_exit
		} else {
			false
		}
	})
}

pub(crate) fn finished_any(record_list: &[Record]) -> bool {
	record_list.iter().any(|record| {
		matches!(
			record.event.clone(),
			Event::TaskFinished {
				duration_ms: _duration_ms,
				exit: _exit,
				outcome: _outcome,
			}
		)
	})
}

pub(crate) fn run_task_debug_list(record_list: &[Record]) -> Vec<String> {
	debug_list(record_list)
		.into_iter()
		.filter(|entry| RUN_TARGET_LIST.contains(&entry.0.as_str()))
		.map(|(_, message)| message)
		.collect()
}

pub(crate) fn warning_list(record_list: &[Record]) -> Vec<String> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::Warn(notice) = record.event.clone() {
				Some(Plain::new(&THEME).line(&StyledLine {
					piece_list: vec![Piece::Prose(notice.prose)],
					tone: Tone::Normal,
				}))
			} else {
				None
			}
		})
		.collect()
}
