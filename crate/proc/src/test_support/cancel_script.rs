use crate::runner::Signal;
use ui::{ChildExit, Event, Record, TaskOutcome};

pub(crate) const STOPPED_AFTER_EXIT: &str = "stopped reading output held after exit";

pub(crate) const KILL_AFTER_GRACE: &str = "killing the process group cause=\"grace expired\"";

pub(crate) fn event_list(record_list: &[Record]) -> Vec<Event> {
	record_list
		.iter()
		.map(|record| record.event.clone())
		.collect()
}

pub(crate) fn killed(duration_ms: u64, signal: Signal) -> Event {
	Event::TaskFinished {
		outcome: TaskOutcome::Failed,
		duration_ms,
		exit: Some(ChildExit::Signal(signal.number())),
	}
}
