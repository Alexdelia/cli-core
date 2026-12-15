use std::fmt::{self, Debug, Formatter};

use super::append::ReportAppend;
use super::tty::ReportTty;
use crate::console::Mode;
use crate::event::{Event, Record, TerminalSize};
use crate::projection::{Frame, Projection, RunState, mode_report};
use crate::report::ReportConfig;
use crate::styled_line::StyledLine;

pub(crate) struct ReportDispatch {
	config: ReportConfig,
	inner: Option<Box<dyn Projection>>,
	mode: Mode,
	show_debug: bool,
}

impl ReportDispatch {
	fn activate(&mut self, record: &Record) {
		if self.inner.is_some() {
			return;
		}
		let report_mode = matches!(
			&record.event,
			Event::RunStarted(header) if header.report_mode
		);
		let projection: Box<dyn Projection> = if report_mode {
			report_projection(self.mode, self.show_debug, self.config)
		} else {
			Box::new(mode_report(self.mode, self.show_debug))
		};
		self.inner = Some(projection);
	}
}

impl Debug for ReportDispatch {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("ReportDispatch")
			.field("activated", &self.inner.is_some())
			.finish_non_exhaustive()
	}
}

impl Projection for ReportDispatch {
	fn abandon(&mut self) -> Frame {
		self.inner
			.as_mut()
			.map_or_else(Frame::default, |inner| inner.abandon())
	}

	fn apply(&mut self, state: &RunState, record: &Record, line: Option<&StyledLine>) -> Frame {
		self.activate(record);
		self.inner
			.as_mut()
			.map_or_else(Frame::default, |inner| inner.apply(state, record, line))
	}

	fn erase_live(&mut self) -> Frame {
		self.inner
			.as_mut()
			.map_or_else(Frame::default, |inner| inner.erase_live())
	}

	fn hold_live(&mut self) -> Frame {
		self.inner
			.as_mut()
			.map_or_else(Frame::default, |inner| inner.hold_live())
	}

	fn redraw_live(&mut self, state: &RunState) -> Frame {
		self.inner
			.as_mut()
			.map_or_else(Frame::default, |inner| inner.redraw_live(state))
	}

	fn release_live(&mut self, state: &RunState) -> Frame {
		self.inner
			.as_mut()
			.map_or_else(Frame::default, |inner| inner.release_live(state))
	}

	fn resize(&mut self, size: Option<TerminalSize>) -> Frame {
		self.inner
			.as_mut()
			.map_or_else(Frame::default, |inner| inner.resize(size))
	}
}

pub(crate) const fn report_dispatch(
	mode: Mode,
	show_debug: bool,
	config: ReportConfig,
) -> ReportDispatch {
	ReportDispatch {
		config,
		inner: None,
		mode,
		show_debug,
	}
}

pub(crate) fn report_projection(
	mode: Mode,
	show_debug: bool,
	config: ReportConfig,
) -> Box<dyn Projection> {
	if mode.live {
		Box::new(ReportTty::new(mode, show_debug, config))
	} else {
		Box::new(ReportAppend::new(mode, show_debug, config))
	}
}

pub(crate) fn report_run_log(mode: Mode, config: ReportConfig) -> Box<dyn Projection> {
	Box::new(ReportAppend::run_log(mode, config))
}
