use ui::{ChildLine, EnvOverride, Event, Stream};

pub(crate) const PARTIAL: &str = "1/2";

pub(crate) fn is_partial(event: &Event) -> bool {
	matches!(event.clone(), Event::TaskPartial { line, stream: Stream::Stdout | Stream::Stderr } if line == ChildLine::new(PARTIAL))
}

pub(crate) fn is_summary(event: &Event) -> bool {
	matches!(
		event.clone(),
		Event::Summary {
			cached: None,
			failed: None,
			duration_ms: _duration,
			outcome: _outcome,
			passed: _passed,
			skipped: None,
			total: _total,
			waiting: _waiting,
		}
	)
}

pub(crate) fn overrides_pager(event: &Event) -> bool {
	let pager = EnvOverride {
		name: "PAGER".to_owned(),
		value: Some("cat".to_owned()),
	};
	started_env(event).is_some_and(|env| env.contains(&pager))
}

pub(crate) fn pipe_environment_is_clean(event: &Event) -> bool {
	started_env(event).is_some_and(|env| env.is_empty())
}

fn started_env(event: &Event) -> Option<Vec<EnvOverride>> {
	if let Event::TaskStarted {
		command: _command,
		invocation: Some(invocation),
		label: _label,
		transform: _transform,
	} = event.clone()
	{
		Some(invocation.env)
	} else {
		None
	}
}
