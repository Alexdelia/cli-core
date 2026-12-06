use std::iter;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use super::{Frame, Projection, Projector, RunState, Sink};
use crate::event::{Record, TaskId, TerminalSize};
use crate::styled_line::StyledLine;
use crate::test_support::script;

#[derive(Debug, Default)]
struct Seen {
	abandoned: u32,
	tail_len_list: Vec<usize>,
}

#[derive(Debug)]
struct Counting {
	seen: Arc<Mutex<Seen>>,
}

impl Projection for Counting {
	fn abandon(&mut self) -> Frame {
		let abandoned = self.seen.lock().unwrap().abandoned;
		self.seen.lock().unwrap().abandoned = abandoned.saturating_add(1);
		Frame(vec![(Sink::Stdout, "abandoned".to_owned())])
	}

	fn apply(&mut self, state: &RunState, record: &Record, line: Option<&StyledLine>) -> Frame {
		if let (Some(_), Some(id)) = (line, record.task) {
			self.seen
				.lock()
				.unwrap()
				.tail_len_list
				.push(state.tail(id).len());
		}
		Frame::default()
	}
}

#[derive(Debug)]
struct Marking;

impl Projection for Marking {
	fn apply(&mut self, _: &RunState, _: &Record, _: Option<&StyledLine>) -> Frame {
		mark("apply")
	}

	fn erase_live(&mut self) -> Frame {
		mark("erase")
	}

	fn hold_live(&mut self) -> Frame {
		mark("hold")
	}

	fn release_live(&mut self, _: &RunState) -> Frame {
		mark("release")
	}

	fn resize(&mut self, _: Option<TerminalSize>) -> Frame {
		mark("resize")
	}
}

fn feed(projector: &mut Projector, record_list: &[Record]) {
	for record in record_list {
		let _frame = projector.apply(record);
	}
}

fn counting_projector(count: usize) -> (Projector, Arc<Mutex<Seen>>) {
	let seen = Arc::new(Mutex::new(Seen::default()));
	let projection_list = iter::repeat_with(|| -> Box<dyn Projection> {
		Box::new(Counting {
			seen: Arc::clone(&seen),
		})
	})
	.take(count)
	.collect();
	(Projector::new(PathBuf::from("/run"), projection_list), seen)
}

#[test]
fn projector_observes_each_record_once() {
	let (mut projector, seen) = counting_projector(3);
	feed(
		&mut projector,
		&[
			script::resized(10, 80),
			script::started(1, "build"),
			script::output(1, "a"),
			script::output(1, "b"),
		],
	);
	assert_eq!(seen.lock().unwrap().tail_len_list, [1, 1, 1, 2, 2, 2]);
}

#[test]
fn projector_exposes_the_shared_state() {
	let (mut projector, _) = counting_projector(1);
	feed(&mut projector, &[script::started(1, "build")]);
	assert!(projector.state().task(TaskId(1)).is_some());
}

#[test]
fn projector_abandons_every_projection_in_order() {
	let (mut projector, seen) = counting_projector(2);
	assert_eq!(
		projector.abandon(),
		[
			(Sink::Stdout, "abandoned".to_owned()),
			(Sink::Stdout, "abandoned".to_owned())
		]
	);
	assert_eq!(seen.lock().unwrap().abandoned, 2);
}

fn mark(what: &str) -> Frame {
	Frame(vec![(Sink::Stdout, what.to_owned())])
}

#[test]
fn projector_forwards_every_live_call() {
	let mut projector = Projector::new(PathBuf::from("/run"), vec![Box::new(Marking)]);
	assert_eq!(projector.erase_live(), mark("erase").0);
	assert_eq!(projector.hold_live(), mark("hold").0);
	assert_eq!(projector.release_live(), mark("release").0);
	assert_eq!(projector.resize(None), mark("resize").0);
	assert_eq!(projector.apply(&script::run_started(None)), mark("apply").0);
}

#[test]
fn projector_debug_shows_the_state_only() {
	let (projector, _) = counting_projector(1);
	let text = format!("{projector:?}");
	assert!(text.starts_with("Projector { state: RunState {"), "{text}");
	assert!(text.ends_with(", .. }"), "{text}");
}
