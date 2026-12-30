use std::collections::HashMap;
use std::path::{Path, PathBuf};

use jiff::Timestamp;

use super::diagnostic_hold::DiagnosticHold;
use super::failure_tail::FailureTail;
use super::recent_line::RecentLine;
use crate::event::{ChildLine, Event, Stream, TransformId};
use crate::prose::Prose;
use crate::resource::{Command, Label};
use crate::sgr::ChildStyle;
use crate::styled_line::StyledLine;
use crate::transform;

const PARTIAL_ORDER: [Stream; 2] = [Stream::Stdout, Stream::Stderr];

#[derive(Clone, Debug)]
pub struct TaskState {
	carried_style: HashMap<Stream, ChildStyle>,
	command: Option<Command>,
	fact: Option<Prose>,
	hold: DiagnosticHold,
	label: Label,
	line_count: u64,
	log_lost: bool,
	log_path: PathBuf,
	partial: HashMap<Stream, StyledLine>,
	recent: RecentLine,
	started_at: Timestamp,
	transform: Vec<TransformId>,
}

impl TaskState {
	#[must_use]
	pub const fn command(&self) -> Option<&Command> {
		self.command.as_ref()
	}

	pub(super) const fn diagnostic_hold(&self) -> &DiagnosticHold {
		&self.hold
	}

	pub(crate) const fn fact(&self) -> Option<&Prose> {
		self.fact.as_ref()
	}

	pub(super) fn failure_tail(&self) -> FailureTail {
		self.recent.failure_tail(self.line_count)
	}

	pub(super) fn finish(&mut self) {
		self.carried_style.clear();
		self.partial.clear();
	}

	pub(super) fn forget_recent(&mut self) {
		self.recent = RecentLine::new();
	}

	pub(super) fn hold(&mut self, event: &Event) {
		self.hold.keep(event);
	}

	pub(super) fn holds(&self, event: &Event) -> bool {
		self.hold.holds(event)
	}

	pub(super) fn kept_log_path(&self) -> Option<&Path> {
		(!self.log_lost).then_some(&self.log_path)
	}

	pub(super) fn know(&mut self, fact: Prose) {
		self.fact = Some(fact);
	}

	#[must_use]
	pub const fn label(&self) -> &Label {
		&self.label
	}

	#[must_use]
	pub const fn line_count(&self) -> u64 {
		self.line_count
	}

	#[must_use]
	pub fn log_path(&self) -> &Path {
		&self.log_path
	}

	pub(super) const fn lose_log(&mut self) {
		self.log_lost = true;
	}

	pub(super) fn new(
		label: Label,
		command: Option<Command>,
		started_at: Timestamp,
		log_path: PathBuf,
		transform: Vec<TransformId>,
	) -> Self {
		Self {
			carried_style: HashMap::new(),
			command,
			fact: None,
			hold: DiagnosticHold::default(),
			label,
			line_count: 0,
			log_lost: false,
			log_path,
			partial: HashMap::new(),
			recent: RecentLine::new(),
			started_at,
			transform,
		}
	}

	pub(super) fn output(&mut self, stream: Stream, line: &ChildLine) -> Option<StyledLine> {
		let _cleared = self.partial.remove(&stream);
		let style = self.carried_style.entry(stream).or_default();
		let transformed = transform::apply(&self.transform, line, *style);
		*style = transformed.end();
		transformed.into_line().map(|text| {
			self.line_count = self.line_count.saturating_add(1);
			self.recent.push(text.clone());
			StyledLine::child(text)
		})
	}

	pub(super) fn partial(&mut self, stream: Stream, line: &ChildLine, shown_now: bool) {
		if !shown_now {
			let _cleared = self.partial.remove(&stream);
			return;
		}
		let style = self.carried_style.get(&stream).copied().unwrap_or_default();
		let shown = transform::apply(&self.transform, line, style)
			.into_line()
			.filter(|text| transform::is_visible(&text.text()));
		let _replaced = match shown {
			Some(text) => self.partial.insert(stream, StyledLine::child(text)),
			None => self.partial.remove(&stream),
		};
	}

	pub(super) fn partial_list(&self) -> Vec<&StyledLine> {
		PARTIAL_ORDER
			.iter()
			.filter_map(|stream| self.partial.get(stream))
			.collect()
	}

	#[must_use]
	pub const fn started_at(&self) -> Timestamp {
		self.started_at
	}

	pub(super) fn tail(&self, height: usize) -> Vec<&StyledLine> {
		self.recent.last(height)
	}
}
