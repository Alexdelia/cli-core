use super::{LineShape, RunCount, summary};
use crate::event::TaskOutcome;
use crate::glyph::GlyphMode;
use crate::test_support::shown::{ansi_line, markup_line, plain_line};

const FAILED: RunCount = RunCount {
	failed: 1,
	passed: 4,
	total: 5,
};
const PASSED: RunCount = RunCount {
	failed: 0,
	passed: 5,
	total: 5,
};

#[test]
fn summary_log() {
	assert_eq!(
		plain_line(&summary(
			TaskOutcome::Failed,
			FAILED,
			62_000,
			LineShape::Log
		)),
		"KO 4|1/5 1m 02s"
	);
	assert_eq!(
		plain_line(&summary(
			TaskOutcome::Passed,
			PASSED,
			62_000,
			LineShape::Log
		)),
		"OK 5|0/5 1m 02s"
	);
}

#[test]
fn summary_terminal_keeps_padding_and_tab() {
	assert_eq!(
		plain_line(&summary(
			TaskOutcome::Failed,
			FAILED,
			62_000,
			LineShape::Terminal
		)),
		"KO   4|1/5\t1m 02s"
	);
	let empty = RunCount {
		failed: 0,
		passed: 0,
		total: 0,
	};
	assert_eq!(
		plain_line(&summary(
			TaskOutcome::Skipped,
			empty,
			0,
			LineShape::Terminal
		)),
		"OK   0|0/0\t0ms"
	);
}

#[test]
fn summary_color_is_syntax() {
	assert_eq!(
		ansi_line(
			GlyphMode::Ascii,
			&summary(TaskOutcome::Passed, PASSED, 10, LineShape::Log)
		),
		"\x1b[32m\x1b[1mOK\x1b[0m \x1b[32m5\x1b[0m\x1b[2m|0/\x1b[0m5 \x1b[36m\x1b[1m10\x1b[0m\x1b[36m\x1b[2mms\x1b[0m"
	);
	assert_eq!(
		markup_line(&summary(TaskOutcome::Failed, FAILED, 10, LineShape::Log)),
		"{outcome}KO{/} {tally}4{/}{separator}|{/}{tally}1{/}{separator}/{/}{tally}5{/} {duration}10ms{/}"
	);
}
