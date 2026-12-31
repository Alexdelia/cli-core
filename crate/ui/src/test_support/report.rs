#![cfg(feature = "report")]

use crate::event::{Event, Notice, Record, RunHeader, SCHEMA, TaskOutcome, TerminalSize};
use crate::fragment::Fragment;
use crate::label;
use crate::prose::Prose;
use crate::prose_part::ProsePart;
use crate::report::{ReportDetailBlock, ReportOutcome, ReportProgress};
use crate::resource::{self, Label};
use crate::{prose, test_support::script};

fn notice(message: &str) -> Notice {
	Prose::new(vec![ProsePart::Text(message.to_owned())]).into()
}

fn parse_label(name: &str) -> Label {
	Label::parse(name).unwrap()
}

pub(crate) fn report_run_started(size_pair: Option<(u16, u16)>) -> Record {
	let size = size_pair.map(|(rows, cols)| TerminalSize { cols, rows });
	script::at(
		None,
		Event::RunStarted(RunHeader {
			argv: Vec::new(),
			cwd: "/".to_owned(),
			pid: 1,
			process: label!("doctor"),
			report_mode: true,
			schema: SCHEMA,
			scope: None,
			size,
			version: "0".to_owned(),
		}),
	)
}

pub(crate) fn row_waiting(id: u32, name: &str) -> Record {
	script::at(
		Some(id),
		Event::ReportRowWaiting {
			label: parse_label(name),
		},
	)
}

pub(crate) fn row_started(id: u32, name: &str) -> Record {
	script::at(
		Some(id),
		Event::ReportRowStarted {
			label: parse_label(name),
		},
	)
}

pub(crate) fn row_detail(id: u32, block: ReportDetailBlock) -> Record {
	script::at(Some(id), Event::ReportDetail { block })
}

pub(crate) fn row_finished(id: u32, outcome: ReportOutcome, duration_ms: u64) -> Record {
	script::at(
		Some(id),
		Event::ReportRowFinished {
			duration_ms,
			outcome,
		},
	)
}

pub(crate) fn row_progress(id: u32, progress: ReportProgress) -> Record {
	script::at(Some(id), Event::ReportProgress { progress })
}

pub(crate) fn global_warn(message: &str) -> Record {
	script::at(None, Event::Warn(notice(message)))
}

pub(crate) fn global_info(fragment_list: Vec<Fragment>) -> Record {
	script::at(None, Event::Info(fragment_list))
}

pub(crate) fn row_error(id: u32, message: &str) -> Record {
	script::at(Some(id), Event::Error(notice(message)))
}

pub(crate) fn row_warn(id: u32, message: &str) -> Record {
	script::at(Some(id), Event::Warn(notice(message)))
}

pub(crate) fn row_info(id: u32, fragment_list: Vec<Fragment>) -> Record {
	script::at(Some(id), Event::Info(fragment_list))
}

pub(crate) fn row_log_pointer(id: u32, path: &str) -> Record {
	script::at(
		Some(id),
		Event::ReportLogPointer {
			path: path.to_owned(),
		},
	)
}

pub(crate) fn row_failing_diagnostic(id: u32, path: &str, line: u32, message: &str) -> Record {
	let fragment = resource::diagnostic(Some(path), Some(line), message);
	let notice = Notice::from(prose!("{}", fragment));
	script::at(Some(id), Event::Error(notice))
}

pub(crate) fn row_untouched_diagnostic(id: u32, path: &str, line: u32, message: &str) -> Record {
	let fragment = resource::diagnostic::untouched(Some(path), Some(line), message);
	let notice = Notice::from(prose!("{}", fragment));
	script::at(Some(id), Event::Warn(notice))
}

pub(crate) fn report_summary(
	failed: Option<u64>,
	outcome: TaskOutcome,
	passed: u64,
	total: u64,
	duration_ms: u64,
) -> Record {
	script::at(
		None,
		Event::Summary {
			cached: None,
			duration_ms,
			failed,
			outcome,
			passed,
			skipped: None,
			total,
			waiting: 0,
		},
	)
}

pub(crate) fn passed_summary(
	cached: Option<u64>,
	skipped: Option<u64>,
	passed: u64,
	duration_ms: u64,
) -> Record {
	script::at(
		None,
		Event::Summary {
			cached,
			duration_ms,
			failed: Some(0),
			outcome: TaskOutcome::Passed,
			passed,
			skipped,
			total: passed,
			waiting: 0,
		},
	)
}

pub(crate) fn trace_finished(id: u32, outcome: TaskOutcome, duration_ms: u64) -> Record {
	script::at(
		Some(id),
		Event::TaskFinished {
			duration_ms,
			exit: None,
			outcome,
		},
	)
}

pub(crate) fn trace_started(id: u32, name: &str) -> Record {
	script::at(
		Some(id),
		Event::TaskStarted {
			command: None,
			invocation: None,
			label: parse_label(name),
			transform: Vec::new(),
		},
	)
}

pub(crate) fn trace_started_with(id: u32, name: &str, argv: &[&str]) -> Record {
	script::at(
		Some(id),
		Event::TaskStarted {
			command: Some(resource::Command::from(argv)),
			invocation: None,
			label: parse_label(name),
			transform: Vec::new(),
		},
	)
}
