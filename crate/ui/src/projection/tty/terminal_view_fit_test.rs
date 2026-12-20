use crate::event::TaskOutcome;
use crate::glyph::GlyphMode;
use crate::test_support::screen::{history, visible};
use crate::test_support::script;
use crate::test_support::tty_terminal::{ascii_terminal, terminal};

fn long_argument() -> String {
	"x".repeat(94)
}

#[test]
fn long_command_is_cut_before_the_duration() {
	let argument = long_argument();
	let record_list = [
		script::run_started(Some((6, 40))),
		script::started_with(1, "build", &["cargo", &argument]),
		script::finished(1, TaskOutcome::Failed, 1250),
	];
	let mut parser = ascii_terminal(6, 40, &record_list);
	assert_eq!(
		history(&mut parser),
		[format!("KO   build cargo {}... 1s 250ms", "x".repeat(11))]
	);
}

#[test]
fn running_long_command_is_cut_with_an_ellipsis() {
	let argument = long_argument();
	let record_list = [
		script::run_started(Some((6, 40))),
		script::started_with(1, "build", &["cargo", &argument]),
	];
	let parser = ascii_terminal(6, 40, &record_list);
	assert_eq!(
		visible(&parser),
		[format!("RUN  build cargo {}... 0s", "x".repeat(11))]
	);
}

#[test]
fn nerd_ellipsis_is_one_cell() {
	let argument = long_argument();
	let record_list = [
		script::run_started(Some((6, 40))),
		script::started_with(1, "build", &["cargo", &argument]),
	];
	let parser = terminal(GlyphMode::Nerd, 6, 40, &record_list);
	assert_eq!(
		visible(&parser),
		[format!(
			"\u{f144} build cargo {}\u{2026} 0s",
			"x".repeat(16)
		)]
	);
}

#[test]
fn fitting_task_line_is_unchanged() {
	let record_list = [
		script::run_started(Some((6, 40))),
		script::started_with(1, "build", &["cargo", "build"]),
		script::finished(1, TaskOutcome::Passed, 340),
	];
	let mut parser = ascii_terminal(6, 40, &record_list);
	assert_eq!(history(&mut parser), ["OK   build cargo build  340ms"]);
}
