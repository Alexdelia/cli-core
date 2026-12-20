use crate::test_support::sandbox::Sandbox;
use crate::{Context, Exit, RunSettingSource, session_run};
use ui::test_support::captured_on::captured_on;
use ui::test_support::recorded::event_list;
use ui::{Event, OutputOption, Terminal, label};

pub(crate) const BODY_EXIT: Exit = Exit::Code(5);

pub(crate) fn run_adjusted(
	sandbox: &Sandbox,
	source: &dyn RunSettingSource,
	body_exit: Exit,
	adjust: fn(Context<'_>) -> Context<'_>,
) -> (Exit, String, String) {
	let mut captured = captured_on(Terminal::default());
	let context = Context {
		run_setting: source,
		..sandbox.context(&mut captured.stdio)
	};
	let exit = session_run(
		adjust(context),
		label!("exec"),
		&[],
		OutputOption::default(),
		async move |_| body_exit,
	);
	(
		exit,
		captured.out.text().unwrap(),
		captured.err.text().unwrap(),
	)
}

pub(crate) fn run_default(sandbox: &Sandbox) -> (Exit, String, String) {
	run_adjusted(sandbox, &sandbox.run_setting, BODY_EXIT, |context| context)
}

pub(crate) fn header_list(sandbox: &Sandbox) -> Vec<ui::RunHeader> {
	event_list(&sandbox.latest_run())
		.unwrap()
		.into_iter()
		.filter_map(|event| {
			if let Event::RunStarted(header) = event {
				Some(header)
			} else {
				None
			}
		})
		.collect()
}
