use jiff::Timestamp;

use super::block::{self, LineShapes};
use super::notice_line::runner_line_list;
use super::row::{RowPhase, RowState};
use super::state::{Change, ReportState};
use crate::event::ReportRowId;
use crate::report::ReportOutcome;
use crate::resource::Label;

fn entered(
	state: &mut ReportState,
	id: ReportRowId,
	label: Label,
	phase: RowPhase,
	at: Timestamp,
) -> Change {
	if let Some(row) = state.row_map.get_mut(&id) {
		row.enter(phase, label, at);
	} else {
		let row = RowState::new(label, phase, state.take_sequence(), at);
		let _absent = state.row_map.insert(id, row);
	}
	Change::Refresh
}

pub(crate) fn finished(
	state: &mut ReportState,
	id: ReportRowId,
	outcome: ReportOutcome,
	duration_ms: u64,
	shapes: LineShapes,
) -> Change {
	let Some(row) = state.row_map.remove(&id) else {
		return Change::None;
	};
	if outcome == ReportOutcome::Failed {
		state.note_failed(row.label());
	}
	if !state.config.shown.shows(outcome) {
		return hidden(&row, shapes);
	}
	Change::Permanent(block::row_block(
		state.config,
		&mut state.budget,
		&row,
		outcome,
		duration_ms,
		shapes,
	))
}

fn hidden(row: &RowState, shapes: LineShapes) -> Change {
	let line_list = runner_line_list(row.runner(), shapes);
	if line_list.is_empty() {
		Change::Refresh
	} else {
		Change::Permanent(line_list)
	}
}

pub(crate) fn started(
	state: &mut ReportState,
	id: ReportRowId,
	label: Label,
	at: Timestamp,
) -> Change {
	entered(state, id, label, RowPhase::Running, at)
}

pub(crate) fn waiting(
	state: &mut ReportState,
	id: ReportRowId,
	label: Label,
	at: Timestamp,
) -> Change {
	entered(state, id, label, RowPhase::Waiting, at)
}
