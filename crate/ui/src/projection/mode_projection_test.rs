use std::path::PathBuf;

use super::mode_projection::mode_projection;
use super::{Frame, Projector, Sink};
use crate::console::{Mode, StreamColor};
use crate::test_support::preset_mode::{MARKUP, PLAIN, TTY};
use crate::test_support::script;

const COLORED_APPEND: Mode = Mode {
	color: StreamColor {
		stderr: false,
		stdout: true,
	},
	..PLAIN
};

fn first_frame(mode: Mode) -> Frame {
	Frame(
		Projector::new(PathBuf::from("/run"), vec![mode_projection(mode, false)])
			.apply(&script::info()),
	)
}

#[test]
fn projection_per_mode() {
	assert_eq!(
		first_frame(PLAIN),
		Frame(vec![(Sink::Stdout, "info: docker\n".to_owned())])
	);
	assert_eq!(
		first_frame(MARKUP),
		Frame(vec![(
			Sink::Stdout,
			"{keyword}info{/}: {label}docker{/}\n".to_owned()
		)])
	);
	let tty_frame = first_frame(TTY);
	assert!(
		tty_frame.0[0].1.contains("\x1b[34m\x1b[1mINFO"),
		"{tty_frame:?}"
	);
	let colored = first_frame(COLORED_APPEND);
	assert!(
		colored.0[0].1.starts_with("\x1b[34m\x1b[1minfo"),
		"{colored:?}"
	);
}

#[test]
fn piped_stdout_with_terminal_stderr_colors_only_the_stderr_line() {
	let stderr_only = Mode {
		color: StreamColor {
			stderr: true,
			stdout: false,
		},
		..PLAIN
	};
	let mut projector = Projector::new(
		PathBuf::from("/run"),
		vec![mode_projection(stderr_only, false)],
	);
	let stdout = projector.apply(&script::info());
	let stderr = projector.apply(&script::error("broken"));
	assert_eq!(stdout, vec![(Sink::Stdout, "info: docker\n".to_owned())]);
	assert_eq!(stderr.len(), 1);
	assert_eq!(stderr[0].0, Sink::Stderr);
	assert!(stderr[0].1.contains("\x1b["), "{stderr:?}");
}
