use crate::event::TaskOutcome;
use crate::glyph::GlyphMode;
use crate::test_support::screen::{history, history_cell_fgcolor, visible, wrapped_row_list};
use crate::test_support::script::{
	finished, output, output_list, resized, run_started, started, timed,
};
use crate::test_support::tty_terminal::{ascii_terminal, terminal, terminal_in};

#[test]
fn tty_success_collapses() {
	let mut record_list = vec![run_started(Some((24, 80))), started(1, "build")];
	record_list.extend(output_list(10, 100, 1, 3));
	record_list.push(timed(400, finished(1, TaskOutcome::Passed, 340)));
	let mut parser = ascii_terminal(24, 80, &record_list);
	assert_eq!(parser.screen().contents(), "OK   build      340ms");
	assert_eq!(history(&mut parser), ["OK   build      340ms"]);
	let cell = parser.screen().cell(0, 0).unwrap();
	assert_eq!(cell.fgcolor(), vt100::Color::Idx(2));
	assert!(cell.bold());
	let label_cell = parser.screen().cell(0, 5).unwrap();
	assert_eq!(label_cell.fgcolor(), vt100::Color::Idx(5));
}

#[test]
fn tty_nerd_glyph_on_finished_line() {
	let record_list = [
		run_started(Some((24, 80))),
		started(1, "build"),
		timed(400, finished(1, TaskOutcome::Passed, 340)),
	];
	let parser = terminal(GlyphMode::Nerd, 24, 80, &record_list);
	assert_eq!(parser.screen().contents(), "\u{f058} build 340ms");
}

#[test]
fn tty_failure_block_replaces_the_window() {
	let tmp = tempfile::tempdir().unwrap();
	let mut record_list = vec![run_started(Some((6, 80))), started(1, "build")];
	record_list.extend(output_list(10, 100, 1, 10));
	record_list.push(timed(2000, finished(1, TaskOutcome::Failed, 1250)));
	let mut parser = terminal_in(tmp.path(), GlyphMode::Ascii, (6, 80), &record_list);
	let mut expected = vec!["RUN  build".to_owned()];
	expected.extend((1_u32..=10).map(|index| format!("line {index}")));
	let pointer = format!("{}/build.log", tmp.path().display());
	expected.extend(wrapped_row_list(&pointer, 80));
	expected.push("KO   build      1s 250ms".to_owned());
	assert_eq!(history(&mut parser), expected);
}

#[test]
fn failure_block_keeps_child_color() {
	let record_list = [
		run_started(Some((10, 40))),
		started(1, "build"),
		timed(100, output(1, "\x1b[31mboom")),
		timed(2000, finished(1, TaskOutcome::Failed, 1250)),
	];
	let mut parser = ascii_terminal(10, 40, &record_list);
	let row_list = history(&mut parser);
	assert_eq!(row_list[..2], ["RUN  build", "boom"]);
	assert_eq!(
		history_cell_fgcolor(&mut parser, 1, 0),
		Some(vt100::Color::Idx(1))
	);
}

#[test]
fn tty_window_rolls() {
	let mut record_list = vec![run_started(Some((4, 80))), started(1, "build")];
	record_list.extend(output_list(100, 100, 1, 10));
	let mut parser = ascii_terminal(4, 80, &record_list);
	let live = ["RUN  build      1s", "line 8", "line 9", "line 10"];
	assert_eq!(visible(&parser), live);
	assert_eq!(history(&mut parser), live);
	assert!(parser.screen().cell(0, 0).unwrap().dim());
}

#[test]
fn tty_running_task_pair_shares_row_set() {
	let mut record_list = vec![
		run_started(Some((7, 80))),
		started(1, "alpha"),
		started(2, "beta"),
	];
	for index in 1..=5 {
		record_list.push(timed(index * 100, output(1, &format!("a{index}"))));
		record_list.push(timed(index * 100 + 50, output(2, &format!("b{index}"))));
	}
	let mut parser = ascii_terminal(7, 80, &record_list);
	let live = [
		"RUN  alpha      0s",
		"a4",
		"a5",
		"RUN  beta       0s",
		"b4",
		"b5",
	];
	assert_eq!(visible(&parser), live);
	assert_eq!(history(&mut parser), live);
}

#[test]
fn tty_resize_shrinks_window() {
	let mut record_list = vec![run_started(Some((10, 80))), started(1, "build")];
	record_list.extend(output_list(100, 100, 1, 5));
	record_list.push(timed(700, resized(3, 80)));
	let parser = ascii_terminal(10, 80, &record_list);
	assert_eq!(visible(&parser), ["RUN  build      0s", "line 4", "line 5"]);
}

#[test]
fn tty_resize_grows_window_with_history() {
	let mut record_list = vec![run_started(Some((3, 80))), started(1, "build")];
	record_list.extend(output_list(100, 100, 1, 5));
	record_list.push(timed(700, resized(10, 80)));
	let parser = ascii_terminal(3, 80, &record_list);
	assert_eq!(
		visible(&parser),
		[
			"RUN  build      0s",
			"line 1",
			"line 2",
			"line 3",
			"line 4",
			"line 5"
		]
	);
}

#[test]
fn tty_tiny_terminal() {
	let mut record_list = vec![run_started(Some((1, 4))), started(1, "build")];
	record_list.extend(output_list(100, 100, 1, 3));
	let running = ascii_terminal(1, 4, &record_list);
	assert_eq!(visible(&running), ["RUN "]);
	record_list.push(timed(500, finished(1, TaskOutcome::Passed, 340)));
	record_list.push(timed(600, started(2, "test")));
	record_list.extend(output_list(700, 100, 2, 3));
	record_list.push(timed(1100, finished(2, TaskOutcome::Failed, 5)));
	let tmp = tempfile::tempdir().unwrap();
	let mut parser = terminal_in(tmp.path(), GlyphMode::Ascii, (1, 4), &record_list);
	let pointer: Vec<char> = tmp
		.path()
		.join("test.log")
		.display()
		.to_string()
		.chars()
		.collect();
	let mut expected: Vec<String> = ["OK  ", "RUN ", "line", " 1", "line", " 2", "line", " 3"]
		.map(str::to_owned)
		.to_vec();
	expected.extend(pointer.chunks(4).map(|chunk| chunk.iter().collect()));
	expected.push("KO  ".to_owned());
	assert_eq!(history(&mut parser), expected);
}

#[test]
fn tty_truncates_long_line() {
	let long_output = format!("\x1b[31m{}\x1b[0m", "x".repeat(50));
	let record_list = [
		run_started(Some((5, 20))),
		started(1, "a-very-long-task-label"),
		timed(100, output(1, &long_output)),
	];
	let parser = ascii_terminal(5, 20, &record_list);
	assert_eq!(
		visible(&parser),
		["RUN  a-very-long-tas", "xxxxxxxxxxxxxxxxxxxx"]
	);
	assert_eq!(
		parser.screen().cell(0, 19).unwrap().fgcolor(),
		vt100::Color::Idx(5)
	);
	assert_eq!(
		parser.screen().cell(1, 19).unwrap().fgcolor(),
		vt100::Color::Idx(1)
	);
}

#[test]
fn tty_window_shows_child_color() {
	let record_list = [
		run_started(Some((5, 40))),
		started(1, "build"),
		timed(100, output(1, "\x1b[31mred\x1b[0m done")),
	];
	let parser = ascii_terminal(5, 40, &record_list);
	assert_eq!(visible(&parser), ["RUN  build      0s", "red done"]);
	assert_eq!(
		parser.screen().cell(1, 0).unwrap().fgcolor(),
		vt100::Color::Idx(1)
	);
	assert_eq!(
		parser.screen().cell(1, 4).unwrap().fgcolor(),
		vt100::Color::Default
	);
}
