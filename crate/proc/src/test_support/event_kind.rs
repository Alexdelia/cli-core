use ui::Event;

pub(crate) fn is_debug(event: &Event) -> bool {
	matches!(
		event.clone(),
		Event::Debug {
			level: _level,
			message: _message,
			target: _target,
		}
	)
}

pub(crate) fn is_summary(event: &Event) -> bool {
	matches!(
		event.clone(),
		Event::Summary {
			cached: _cached,
			duration_ms: _duration_ms,
			failed: _failed,
			outcome: _outcome,
			passed: _passed,
			skipped: _skipped,
			total: _total,
			waiting: _waiting,
		}
	)
}

pub(crate) fn is_task_finished(event: &Event) -> bool {
	matches!(
		event.clone(),
		Event::TaskFinished {
			duration_ms: _duration_ms,
			exit: _exit,
			outcome: _outcome,
		}
	)
}

pub(crate) fn is_task_output(event: &Event) -> bool {
	matches!(
		event.clone(),
		Event::TaskOutput {
			line: _line,
			stream: _stream,
		}
	)
}

pub(crate) fn is_task_partial(event: &Event) -> bool {
	matches!(
		event.clone(),
		Event::TaskPartial {
			line: _line,
			stream: _stream,
		}
	)
}

pub(crate) fn is_task_started(event: &Event) -> bool {
	matches!(
		event.clone(),
		Event::TaskStarted {
			command: _command,
			invocation: _invocation,
			label: _label,
			transform: _transform,
		}
	)
}
