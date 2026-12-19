use serde::Serialize;

use super::LineShape;
use crate::fragment::Fragment;
use crate::joint::Joint;
use crate::leaf::Leaf;
use crate::piece::Piece;
use crate::report::{ReportProgress, ReportProgressRow, ReportRate};
use crate::resource::{self, Label, Outcome, separator, tally, word};
use crate::span::Span;
use crate::styled_line::StyledLine;
use crate::tone::Tone;

#[derive(Serialize)]
struct ProgressText(String);

impl Leaf for ProgressText {
	const PATH: &'static str = "progress.text";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(resource::count::DONE, self.0.clone())]
	}
}

fn rate_fragment(rate: &ReportRate) -> Fragment {
	let value = format!("{rate_value:.1}", rate_value = rate.value());
	let text = if rate.unit().is_empty() {
		value
	} else {
		format!("{value} {unit}", unit = rate.unit())
	};
	Fragment::from(ProgressText(text))
}

fn append_count(piece_list: &mut Vec<Piece>, row: &ReportProgressRow) {
	if let Some(done) = row.done {
		piece_list.push(Piece::Joint(Joint::Space));
		let count = row.total.map_or_else(
			|| resource::number(done),
			|total| resource::count(done, total),
		);
		piece_list.push(Piece::Fragment(count));
	}
}

fn lead(outcome: Outcome) -> Vec<Piece> {
	vec![
		Piece::Fragment(Fragment::from(outcome)),
		Piece::Joint(Joint::Space),
	]
}

fn row_line(outcome: Outcome, row: &ReportProgressRow, _shape: LineShape) -> StyledLine {
	let mut piece_list = lead(outcome);
	piece_list.push(Piece::Fragment(row.label.clone()));
	append_count(&mut piece_list, row);
	piece_list.push(Piece::Joint(Joint::Space));
	piece_list.push(Piece::Fragment(resource::elapsed(row.elapsed)));
	StyledLine {
		piece_list,
		tone: Tone::Pending,
	}
}

#[must_use]
pub fn report_progress_active(row: &ReportProgressRow, shape: LineShape) -> StyledLine {
	row_line(Outcome::Run, row, shape)
}

#[must_use]
pub fn report_progress_total(
	label: &Label,
	progress: &ReportProgress,
	_shape: LineShape,
) -> StyledLine {
	let mut piece_list = lead(Outcome::Run);
	piece_list.push(Piece::Fragment(resource::label(label.clone())));
	piece_list.push(Piece::Joint(Joint::Space));
	piece_list.extend(
		[
			tally::passed(progress.passed()),
			separator::bar(),
			tally::failed(progress.failed),
			separator::slash(),
			tally::total(progress.total),
		]
		.map(Piece::Fragment),
	);
	piece_list.push(Piece::Joint(Joint::Space));
	piece_list.push(Piece::Fragment(resource::elapsed(progress.elapsed)));
	piece_list.push(Piece::Joint(Joint::Space));
	piece_list.push(Piece::Fragment(progress.rate.as_ref().map_or_else(
		|| Fragment::from(ProgressText("--".to_owned())),
		rate_fragment,
	)));
	piece_list.push(Piece::Joint(Joint::Space));
	piece_list.push(Piece::Fragment(word::eta()));
	piece_list.push(Piece::Joint(Joint::Space));
	piece_list.push(Piece::Fragment(progress.eta.map_or_else(
		|| Fragment::from(ProgressText("--".to_owned())),
		resource::elapsed,
	)));
	StyledLine {
		piece_list,
		tone: Tone::Pending,
	}
}

#[must_use]
pub fn report_progress_waiting(row: &ReportProgressRow, shape: LineShape) -> StyledLine {
	row_line(Outcome::Wait, row, shape)
}
