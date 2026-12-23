use super::ready_seen::ReadySeen;
use super::ready_watch::ReadyWatch;
use super::{Frame, Projection, RunState, Sink};
use crate::event::{ChildExit, Event, FollowEnd, ReadyEnd, Record, TaskOutcome, TerminalSize};
use crate::label;
use crate::resource;
use crate::styled_line::StyledLine;
use crate::test_support::script;
use crate::test_support::solo::Solo;

const MARK: &str = "mark";

#[derive(Debug)]
struct Marking;

impl Projection for Marking {
	fn abandon(&mut self) -> Frame {
		mark("abandon")
	}

	fn apply(&mut self, _: &RunState, _: &Record, _: Option<&StyledLine>) -> Frame {
		mark("apply")
	}

	fn end_live(&mut self) -> Frame {
		mark("end")
	}

	fn erase_live(&mut self) -> Frame {
		mark("erase")
	}

	fn hold_live(&mut self) -> Frame {
		mark("hold")
	}

	fn redraw_live(&mut self, _: &RunState) -> Frame {
		mark("redraw")
	}

	fn release_live(&mut self, _: &RunState) -> Frame {
		mark("release")
	}

	fn resize(&mut self, _: Option<TerminalSize>) -> Frame {
		mark("resize")
	}

	fn settle_live(&mut self, _: &RunState) -> Frame {
		mark("settle")
	}
}

fn mark(what: &str) -> Frame {
	Frame(vec![(Sink::Stdout, format!("{MARK} {what}"))])
}

fn watched() -> (Solo<ReadyWatch>, ReadySeen) {
	let seen = ReadySeen::default();
	(
		Solo::new(ReadyWatch::new(Box::new(Marking), seen.clone())),
		seen,
	)
}

#[test]
fn ready_info_marks_the_run_ready() {
	let (mut watch, seen) = watched();
	let _frame = watch.apply(&script::info());
	assert!(!seen.is_ready());
	let ready = script::at(
		None,
		Event::Info(vec![resource::ready(
			label!("multi-simu"),
			&[(label!("smtp"), 1)],
		)]),
	);
	assert_eq!(watch.apply(&ready), mark("apply"));
	assert_eq!(seen.end(), ReadyEnd::Ready);
}

#[test]
fn worst_task_end_is_kept_until_ready() {
	let (mut watch, seen) = watched();
	assert_eq!(seen.end(), ReadyEnd::Ended(FollowEnd::Gone));
	watch.feed(&[
		script::started(0, "multi-simu"),
		script::exited(0, TaskOutcome::Failed, 5, ChildExit::Code(3)),
		script::finished(7, TaskOutcome::Failed, 5),
	]);
	assert_eq!(
		seen.end(),
		ReadyEnd::Ended(FollowEnd::Failed {
			code: 3_i32,
			task: label!("multi-simu"),
		})
	);
}

#[test]
fn every_projection_call_reaches_the_inner_one() {
	let (mut watch, _seen) = watched();
	assert_eq!(watch.end_live(), mark("end"));
	assert_eq!(watch.erase_live(), mark("erase"));
	assert_eq!(watch.resize(None), mark("resize"));
	assert_eq!(watch.redraw_live(), mark("redraw"));
	assert_eq!(watch.hold_live(), mark("hold"));
	assert_eq!(watch.release_live(), mark("release"));
	assert_eq!(watch.settle_live(), mark("settle"));
	let mut bare = ReadyWatch::new(Box::new(Marking), ReadySeen::default());
	assert_eq!(bare.abandon(), mark("abandon"));
}

#[test]
fn ready_watch_debug_hides_the_inner_projection() {
	let watch = ReadyWatch::new(Box::new(Marking), ReadySeen::default());
	assert_eq!(format!("{watch:?}"), "ReadyWatch { .. }");
}
