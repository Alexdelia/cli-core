#![cfg(feature = "report")]

use crate::console::{Mode, StreamColor};
use crate::event::Record;
use crate::projection::{Frame, ReportTty, Sink};
use crate::report::ReportConfig;
use crate::test_support::preset_mode::TTY;
use crate::test_support::solo::Solo;

fn live_mode() -> Mode {
	Mode {
		color: StreamColor {
			stderr: false,
			stdout: false,
		},
		..TTY
	}
}

pub(crate) fn configured_tty(config: ReportConfig) -> Solo<ReportTty> {
	Solo::new(ReportTty::new(live_mode(), false, config))
}

pub(crate) fn tty(verbose: bool) -> Solo<ReportTty> {
	configured_tty(ReportConfig {
		verbose,
		..ReportConfig::default()
	})
}

pub(crate) fn frame_text(frame: Frame) -> String {
	assert!(
		frame.0.iter().all(|entry| entry.0 == Sink::Stdout),
		"{frame:?}"
	);
	frame.0.into_iter().map(|entry| entry.1).collect()
}

pub(crate) fn apply_text(solo: &mut Solo<ReportTty>, record: &Record) -> String {
	frame_text(solo.apply(record))
}

pub(crate) fn step(solo: &mut Solo<ReportTty>, record: &Record) {
	let _text = apply_text(solo, record);
}
