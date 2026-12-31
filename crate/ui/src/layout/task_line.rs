use std::time::Duration;

use super::LineShape;
use super::shown_label_and_command::shown_label_and_command;
use super::spacing::{space_joined, space_led};
use super::verdict::task_verdict;
use crate::event::TaskOutcome;
use crate::fragment::Fragment;
use crate::joint::Joint;
use crate::piece::Piece;
use crate::prose::Prose;
use crate::resource::{self, Command, Label, Outcome, separator};
use crate::styled_line::StyledLine;
use crate::tone::Tone;

#[must_use]
pub fn task_head(label: &Label, command: Option<&Command>, shape: LineShape) -> StyledLine {
	match shape {
		LineShape::Log => StyledLine {
			piece_list: output_head(label, command),
			tone: Tone::Normal,
		},
		LineShape::Terminal => StyledLine {
			piece_list: lead_with_command(shape, Outcome::Run, label, command),
			tone: Tone::Pending,
		},
	}
}

#[must_use]
pub fn task_running(label: &Label, command: Option<&Command>, elapsed: Duration) -> StyledLine {
	let shape = LineShape::Terminal;
	let mut line = task_head(label, command, shape);
	line.piece_list.push(Piece::Joint(shape.column_joint()));
	line.piece_list
		.push(Piece::Fragment(resource::elapsed(elapsed)));
	line
}

#[must_use]
pub fn task_finished(
	outcome: TaskOutcome,
	label: &Label,
	command: Option<&Command>,
	duration_ms: u64,
	shape: LineShape,
) -> StyledLine {
	ended(
		lead_with_command(shape, task_verdict(outcome), label, command),
		duration_ms,
		shape,
	)
}

#[must_use]
pub fn task_known(
	label: &Label,
	command: Option<&Command>,
	fact: &Prose,
	duration_ms: u64,
	shape: LineShape,
) -> StyledLine {
	let mut piece_list = lead_with_command(shape, Outcome::Ok, label, command);
	piece_list.push(Piece::Joint(Joint::Space));
	piece_list.push(Piece::Prose(fact.clone()));
	ended(piece_list, duration_ms, shape)
}

fn ended(mut piece_list: Vec<Piece>, duration_ms: u64, shape: LineShape) -> StyledLine {
	piece_list.push(Piece::Joint(shape.column_joint()));
	piece_list.push(Piece::Fragment(resource::duration(Duration::from_millis(
		duration_ms,
	))));
	StyledLine {
		piece_list,
		tone: Tone::Normal,
	}
}

fn lead_with_command(
	shape: LineShape,
	outcome: Outcome,
	label: &Label,
	command: Option<&Command>,
) -> Vec<Piece> {
	let mut piece_list = shape.lead(outcome);
	piece_list.extend(space_joined(shown_label_and_command(label, command)));
	piece_list
}

fn output_head(label: &Label, command: Option<&Command>) -> Vec<Piece> {
	let mut piece_list = vec![Piece::Fragment(resource::label(label.clone()))];
	piece_list.extend(space_led([separator::dollar()]));
	piece_list.extend(space_led(command.cloned().map(Fragment::from)));
	piece_list
}
