use std::time::Duration;

use app::Exit;
use proc::test_support::scripted_interrupt::ScriptedInterrupt;
use proc::{Interrupt, SignalSource};
use ui::label;
use ui::resource;
use ui::test_support::captured::{Captured, captured};
use ui::test_support::preset_mode::PLAIN;
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};

use crate::interruptible_pick;
use crate::test_support::paused_watch_setup::paused_watch_setup;

fn answering(answer: ScriptedAnswer) -> Captured {
	let captured = captured(Some((10, 40)));
	Captured {
		stdio: captured
			.stdio
			.with_prompter(Box::new(ScriptedPrompter::new(vec![answer]))),
		..captured
	}
}

fn picked(source: &dyn SignalSource, captured: &mut Captured) -> String {
	let answer = paused_watch_setup(source)
		.listening(&mut captured.stdio, PLAIN, |stdio, watch| {
			interruptible_pick(watch, stdio, PLAIN, &[resource::label(label!("demo"))])
		})
		.unwrap();
	format!("{answer:?}")
}

#[test]
fn signal_while_waiting_exits_with_its_number() {
	for (interrupt, code) in [
		(Interrupt::Terminate, 143),
		(Interrupt::Hangup, 129),
		(Interrupt::Interrupt, 130),
	] {
		let source = ScriptedInterrupt::new(vec![(Duration::ZERO, interrupt)]);
		let mut captured = answering(ScriptedAnswer::WaitUntilInterrupted);
		assert_eq!(
			picked(&source, &mut captured),
			format!("Err({:?})", Exit::Code(code))
		);
		assert_eq!(captured.err.text().unwrap(), "");
	}
}

#[test]
fn interrupted_prompt_without_a_signal_is_ctrl_c() {
	let source = ScriptedInterrupt::new(Vec::new());
	let mut captured = answering(ScriptedAnswer::Interrupt);
	assert_eq!(picked(&source, &mut captured), "Err(Code(130))");
}

#[test]
fn answer_and_ask_error_pass_through() {
	let source = ScriptedInterrupt::new(Vec::new());
	let mut captured = answering(ScriptedAnswer::Pick(Some(0)));
	assert_eq!(picked(&source, &mut captured), "Ok(Ok(Some(0)))");
	assert_eq!(
		picked(&source, &mut captured),
		"Ok(Err(Io(Kind(UnexpectedEof))))"
	);
}
