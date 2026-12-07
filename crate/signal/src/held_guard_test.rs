use std::cell::Cell;
use std::rc::Rc;

use app::test_support::sandbox::Sandbox;
use app::{Exit, session_run};
use ui::test_support::captured::captured;
use ui::test_support::recorded::event_list;
use ui::{Event, OutputOption, label};

use crate::HeldGuard;

struct DropFlag(Rc<Cell<bool>>);

impl Drop for DropFlag {
	fn drop(&mut self) {
		self.0.set(true);
	}
}

fn debug_message_list(event_list: Vec<Event>) -> Vec<String> {
	event_list
		.into_iter()
		.filter_map(|event| {
			if let Event::Debug {
				message,
				level: _level,
				target: _target,
			} = event
			{
				Some(message)
			} else {
				None
			}
		})
		.collect()
}

#[test]
fn held_guard_releases_with_its_label() {
	let sandbox = Sandbox::new().unwrap();
	let mut captured = captured(None);
	let dropped = Rc::new(Cell::new(false));
	let dropped_during_body = Cell::new(true);
	let held = Rc::clone(&dropped);
	let exit = session_run(
		sandbox.context(&mut captured.stdio),
		label!("demo"),
		&[],
		OutputOption::default(),
		async |session| {
			session.guard(Box::new(HeldGuard::new(
				label!("demo-hold"),
				DropFlag(held),
			)));
			dropped_during_body.set(dropped.get());
			Exit::Ok
		},
	);
	let message_list = debug_message_list(event_list(&sandbox.latest_run()).unwrap());
	assert_eq!(exit, Exit::Ok);
	assert!(!dropped_during_body.get());
	assert!(dropped.get());
	assert_eq!(
		message_list,
		["guard release guard=\"demo-hold\" result=\"released\""]
	);
}

#[test]
fn held_guard_debug_shows_its_label_only() {
	let guard = HeldGuard::new(label!("demo-hold"), 7_u8);
	assert_eq!(
		format!("{guard:?}"),
		format!("HeldGuard {{ label: {:?}, .. }}", label!("demo-hold"))
	);
}
