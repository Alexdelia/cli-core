use super::{Frame, Sink, TaskLog};
use crate::core_theme::THEME;
use crate::event::{Event, Notice, TaskId};
use crate::prose;
use crate::resource::secret;
use crate::serializer::Plain;
use crate::test_support::append_run::{append, log_append, run};
use crate::test_support::script;
use crate::test_support::solo::Solo;
use std::slice;

#[test]
fn run_log_holds_placeholder() {
	let record = script::at(None, Event::Info(vec![secret("pw-fake")]));
	let mut console = append(true, Sink::Stdout);
	let mut file = append(false, Sink::RunLog);
	assert_eq!(
		run(&mut console, slice::from_ref(&record)),
		[(Sink::Stdout, "info: pw-fake\n".to_owned())]
	);
	assert_eq!(
		run(&mut file, &[record]),
		[(Sink::RunLog, "info: <hidden>\n".to_owned())]
	);
}

#[test]
fn run_log_hides_secret_inside_prose() {
	let record = script::at(
		None,
		Event::Error(Notice {
			prose: prose!("login {}", secret("pw-fake")),
			help: None,
		}),
	);
	let frame = run(&mut append(false, Sink::RunLog), &[record]);
	assert_eq!(
		frame,
		[(Sink::RunLog, "error: login <hidden>\n".to_owned())]
	);
}

#[test]
fn secret_reaches_run_log_and_task_log_redacted() {
	let notice = script::at(
		None,
		Event::Warn(prose!("login {}", secret("pw-fake")).into()),
	);
	let record_list = [
		script::started(1, "build"),
		notice,
		script::output(1, "compiling"),
	];
	let mut terminal = append(true, Sink::Stdout);
	let mut run_log = append(false, Sink::RunLog);
	let mut task_log_append = append(false, Sink::TaskLog(TaskId(1)));
	let mut task_log = Solo::new(TaskLog);
	assert_eq!(
		run(&mut terminal, &record_list),
		[(Sink::Stderr, "warning: login pw-fake\n".to_owned())]
	);
	assert_eq!(
		run(&mut run_log, &record_list),
		[(Sink::RunLog, "warning: login <hidden>\n".to_owned())]
	);
	assert_eq!(
		run(&mut task_log_append, &record_list),
		[(
			Sink::TaskLog(TaskId(1)),
			"warning: login <hidden>\n".to_owned()
		)]
	);
	let task_log_text: String = record_list
		.iter()
		.flat_map(|record| task_log.apply(record).0)
		.map(|(_, text)| text)
		.collect();
	assert_eq!(task_log_text, "compiling\n");
}

#[test]
fn append_has_no_live_region() {
	let mut append = append(true, Sink::Stdout);
	assert_eq!(append.abandon(), Frame::default());
	assert_eq!(append.erase_live(), Frame::default());
	assert_eq!(append.hold_live(), Frame::default());
	assert_eq!(append.redraw_live(), Frame::default());
	assert_eq!(append.release_live(), Frame::default());
	assert_eq!(append.resize(None), Frame::default());
}

#[test]
fn append_debug_names_its_sink_without_the_serializer() {
	let append = log_append(Box::new(Plain::new(&THEME)), false, Sink::RunLog);
	assert_eq!(
		format!("{append:?}"),
		"Append { diagnostic_shape: Log, shape: Log, show_debug: false, split_stderr: false, target: RunLog, .. }"
	);
}
