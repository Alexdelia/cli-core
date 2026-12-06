use super::fit_line::fit_line;
use crate::core_theme::THEME;
use crate::event::TaskOutcome;
use crate::glyph::GlyphMode;
use crate::label;
use crate::layout::{self, LineShape};
use crate::resource::Command;
use crate::serializer::Ansi;
use crate::styled_line::StyledLine;

fn finished(command: &Command) -> StyledLine {
	layout::task_finished(
		TaskOutcome::Failed,
		&label!("build"),
		Some(command),
		1250,
		LineShape::Terminal,
	)
}

fn plain(line: &StyledLine, col_count: Option<usize>) -> String {
	fit_line(&Ansi::new(&THEME, GlyphMode::Ascii, false), line, col_count)
}

#[test]
fn unknown_width_keeps_the_whole_line() {
	let long = "x".repeat(200);
	let command = Command::from(["cargo", long.as_str()].as_slice());
	let line = finished(&command);
	assert_eq!(
		plain(&line, None),
		format!("KO   build cargo {}\t1s 250ms", "x".repeat(200))
	);
}

fn release_build() -> Command {
	Command::from(["cargo", "build", "--release"].as_slice())
}

#[test]
fn only_the_command_shrinks() {
	let line = finished(&release_build());
	assert_eq!(
		plain(&line, Some(40)),
		"KO   build cargo build --rel...\t1s 250ms"
	);
	assert_eq!(plain(&line, Some(24)), "KO   build c...\t1s 250ms");
}

#[test]
fn the_ellipsis_is_dim() {
	let line = finished(&release_build());
	let text = fit_line(&Ansi::new(&THEME, GlyphMode::Ascii, true), &line, Some(40));
	assert!(text.contains("--rel\x1b[0m\x1b[2m...\x1b[0m\t"), "{text:?}");
}

#[test]
fn too_narrow_for_verdict_label_and_duration_cuts_the_line() {
	let line = finished(&release_build());
	assert_eq!(plain(&line, Some(23)), "KO   build cargo build ");
	assert_eq!(plain(&line, Some(12)), "KO   build c");
}

#[test]
fn line_without_command_is_cut() {
	let line = layout::task_finished(
		TaskOutcome::Passed,
		&label!("build"),
		None,
		340,
		LineShape::Terminal,
	);
	assert_eq!(plain(&line, Some(12)), "OK   build");
}

#[test]
fn wide_character_never_straddles_the_cut() {
	let wide = format!("x{}", "\u{4e2d}".repeat(20));
	let line = finished(&Command::from([wide.as_str()].as_slice()));
	assert_eq!(
		plain(&line, Some(40)),
		format!("KO   build 'x{}...\t1s 250ms", "\u{4e2d}".repeat(7))
	);
}

#[test]
fn empty_command_line_is_cut() {
	let line = finished(&Command::from([].as_slice()));
	assert_eq!(plain(&line, Some(12)), "KO   build ");
}
