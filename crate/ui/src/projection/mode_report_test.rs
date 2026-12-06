use std::path::PathBuf;

use super::mode_projection::mode_projection;
use super::mode_report::mode_report;
use super::{Frame, Projector, Sink};
use crate::console::{Mode, StreamColor};
use crate::test_support::preset_mode::{MARKUP, PLAIN, TTY};
use crate::test_support::script;

fn report_frame(mode: Mode) -> Frame {
	Frame(
		Projector::new(
			PathBuf::from("/run"),
			vec![Box::new(mode_report(mode, false))],
		)
		.apply(&script::warn("careful")),
	)
}

#[test]
fn report_follows_the_stream_color_per_sink() {
	let stderr_only = Mode {
		color: StreamColor {
			stderr: true,
			stdout: false,
		},
		..PLAIN
	};
	let mut projector = Projector::new(
		PathBuf::from("/run"),
		vec![Box::new(mode_report(stderr_only, false))],
	);
	let frame = projector.apply(&script::warn("careful"));
	assert_eq!(frame.len(), 1);
	assert!(frame[0].1.contains("\x1b["), "{frame:?}");
}

#[test]
fn projection_and_report_show_debug_only_when_asked() {
	for mode in [PLAIN, TTY] {
		for show_debug in [false, true] {
			let mut projection = Projector::new(
				PathBuf::from("/run"),
				vec![mode_projection(mode, show_debug)],
			);
			let mut report = Projector::new(
				PathBuf::from("/run"),
				vec![Box::new(mode_report(mode, show_debug))],
			);
			for frame in [
				projection.apply(&script::debug()),
				report.apply(&script::debug()),
			] {
				let text: String = frame.into_iter().map(|(_, text)| text).collect();
				assert_eq!(
					text.contains("spawned"),
					show_debug,
					"{mode:?} {show_debug} {text:?}"
				);
			}
		}
	}
}

#[test]
fn report_projection_per_mode() {
	assert_eq!(
		report_frame(PLAIN),
		Frame(vec![(Sink::Stderr, "warning: careful\n".to_owned())])
	);
	assert_eq!(
		report_frame(MARKUP),
		Frame(vec![(
			Sink::Stderr,
			"{keyword}warning{/}: careful\n".to_owned()
		)])
	);
	assert_eq!(
		report_frame(TTY),
		Frame(vec![(
			Sink::Stdout,
			"\x1b[33m\x1b[1mwarning\x1b[0m: careful\n".to_owned()
		)])
	);
}
