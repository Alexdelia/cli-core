use super::RunState;
use super::final_line::FinalLine;
use super::finished_task::finished;
use crate::event::{Event, Record, TaskOutcome};
use crate::layout::{self, LineShape, RunCount};

pub(crate) fn final_line_list(
	state: &RunState,
	record: &Record,
	shape: LineShape,
	diagnostic_shape: LineShape,
	show_debug: bool,
) -> Vec<FinalLine> {
	if state.holds(record) {
		return Vec::new();
	}
	match (record.event.clone(), show_debug) {
		(
			Event::Debug {
				level,
				message,
				target,
			},
			true,
		) => FinalLine::diagnostic_list(vec![layout::debug(level, &target, &message)]),
		(Event::Error(notice), _) => {
			FinalLine::diagnostic_list(layout::error(&notice, diagnostic_shape))
		}
		(Event::Info(fragment_list), _) => {
			vec![FinalLine::whole(layout::info(&fragment_list, shape))]
		}
		(
			Event::Summary {
				cached: _cached,
				duration_ms,
				failed: _failed,
				outcome,
				passed,
				skipped: _skipped,
				total,
				waiting: _waiting,
			},
			_,
		) => vec![summary(state, outcome, (passed, total), duration_ms, shape)],
		(
			Event::TaskFinished {
				duration_ms,
				exit: _exit,
				outcome,
			},
			_,
		) => finished(
			state,
			record.task,
			outcome,
			duration_ms,
			(shape, diagnostic_shape),
		),
		(Event::Warn(notice), _) => {
			FinalLine::diagnostic_list(layout::warn(&notice, diagnostic_shape))
		}
		_ => Vec::new(),
	}
}

fn summary(
	state: &RunState,
	outcome: TaskOutcome,
	(passed, total): (u64, u64),
	duration_ms: u64,
	shape: LineShape,
) -> FinalLine {
	let count = RunCount {
		failed: state.failed_count(),
		passed,
		total,
	};
	FinalLine::cut(layout::summary(outcome, count, duration_ms, shape))
}
