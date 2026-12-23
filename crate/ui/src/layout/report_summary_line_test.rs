use super::{LineShape, ReportCount, RunCount, report_summary, summary};
use crate::event::TaskOutcome;
use crate::glyph::GlyphMode;
use crate::styled_line::StyledLine;
use crate::test_support::shown::{ansi_line, markup_line, plain_line};

const RUN: RunCount = RunCount {
	failed: 0,
	passed: 3,
	total: 3,
};

fn line(cached: u64, skipped: u64, shape: LineShape) -> StyledLine {
	let count = ReportCount {
		cached,
		run: RUN,
		skipped,
	};
	report_summary(TaskOutcome::Passed, count, 2_010, shape)
}

#[test]
fn cached_and_skipped_sit_between_count_and_duration() {
	assert_eq!(
		plain_line(&line(58, 1, LineShape::Log)),
		"OK 3|0/3 CACHE 58 SKIP 1 2s 010ms"
	);
	assert_eq!(
		plain_line(&line(58, 1, LineShape::Terminal)),
		"OK   3|0/3 CACHE 58 SKIP 1\t2s 010ms"
	);
}

#[test]
fn zero_count_is_left_out() {
	assert_eq!(
		plain_line(&line(0, 1, LineShape::Log)),
		"OK 3|0/3 SKIP 1 2s 010ms"
	);
	assert_eq!(
		plain_line(&line(58, 0, LineShape::Log)),
		"OK 3|0/3 CACHE 58 2s 010ms"
	);
	assert_eq!(
		line(0, 0, LineShape::Log),
		summary(TaskOutcome::Passed, RUN, 2_010, LineShape::Log)
	);
}

#[test]
fn token_keeps_its_row_style() {
	assert_eq!(
		markup_line(&line(58, 1, LineShape::Log)),
		"{outcome}OK{/} {tally}3{/}{separator}|{/}{tally}0{/}{separator}/{/}{tally}3{/} {outcome}CACHE{/} {count}58{/} {outcome}SKIP{/} {count}1{/} {duration}2s 010ms{/}"
	);
	let colored = ansi_line(GlyphMode::Ascii, &line(0, 1, LineShape::Log));
	assert!(
		colored.contains("\x1b[34m\x1b[2mSKIP\x1b[0m"),
		"{colored:?}"
	);
}
