use super::block::{LineShapes, row_block, summary_line};
use super::row::{RowPhase, RowState};
use crate::event::{Notice, TaskOutcome};
use crate::layout::LineShape;
use crate::prose::Prose;
use crate::prose_part::ProsePart;
use crate::report::{ReportConfig, ReportOutcome};
use crate::resource::{self, Label};
use crate::serializer::{Plain, Serializer as _};
use crate::styled_line::StyledLine;
use crate::{THEME, label, prose};

fn label_of(name: &str) -> Label {
	Label::parse(name).unwrap()
}

fn text_notice(text: &str) -> Notice {
	Notice::from(Prose::new(vec![ProsePart::Text(text.to_owned())]))
}

fn shapes() -> LineShapes {
	LineShapes {
		diagnostic: LineShape::Log,
		main: LineShape::Log,
	}
}

fn plain(line: &StyledLine) -> String {
	Plain::new(&THEME).line(line)
}

#[test]
fn block_orders_categories_and_tracks_channel_and_fit() {
	let mut row = RowState::new(
		label_of("typos"),
		RowPhase::Running,
		0,
		jiff::Timestamp::UNIX_EPOCH,
	);
	let failing = Notice::from(prose!(
		"{}",
		resource::diagnostic(Some("a.py"), Some(1), "bad")
	));
	let untouched = Notice::from(prose!(
		"{}",
		resource::diagnostic::untouched(Some("b.py"), Some(2), "old")
	));
	let runner_warn = text_notice("check: stale");
	let runner_error = text_notice("check: crashed");
	row.attach_error(failing);
	row.attach_warn(untouched);
	row.attach_warn(runner_warn);
	row.attach_error(runner_error);
	row.attach_pointer("/run/typos.log".into());
	row.attach_info(vec![resource::label(label!("detail"))]);
	let config = ReportConfig {
		all: true,
		detail_block_limit: 32,
		detail_line_limit: 20,
		diagnostic_limit: 32,
		verbose: true,
	};
	let block = row_block(config, &row, ReportOutcome::Failed, 5, shapes());
	let text_list: Vec<String> = block.iter().map(|entry| plain(&entry.line)).collect();
	assert_eq!(
		text_list,
		[
			"KO typos 5ms",
			"error: a.py:1: bad",
			"warning: check: stale",
			"error: check: crashed",
			"log: /run/typos.log",
			"warning: b.py:2: old",
			"info: detail",
		]
	);
	let diagnostic_list: Vec<bool> = block.iter().map(|entry| entry.diagnostic).collect();
	assert_eq!(
		diagnostic_list,
		[false, true, true, true, false, true, false]
	);
}

#[test]
fn hidden_default_omits_untouched_and_info() {
	let mut row = RowState::new(
		label_of("clippy"),
		RowPhase::Waiting,
		0,
		jiff::Timestamp::UNIX_EPOCH,
	);
	row.attach_warn(Notice::from(prose!(
		"{}",
		resource::diagnostic::untouched(Some("b.py"), Some(2), "old")
	)));
	row.attach_info(vec![resource::label(label!("detail"))]);
	let block = row_block(
		ReportConfig::default(),
		&row,
		ReportOutcome::Passed,
		3,
		shapes(),
	);
	let text_list: Vec<String> = block.iter().map(|entry| plain(&entry.line)).collect();
	assert_eq!(text_list, ["OK clippy 3ms"]);
}

#[test]
fn summary_line_uses_event_failed_count_and_zero_counts() {
	let failed = summary_line(Some(2), TaskOutcome::Failed, 3, 5, 90, shapes());
	assert_eq!(plain(&failed.line), "KO 3|2/5 90ms");
	let all_cached = summary_line(Some(0), TaskOutcome::Passed, 0, 0, 4, shapes());
	assert_eq!(plain(&all_cached.line), "OK 0|0/0 4ms");
}
