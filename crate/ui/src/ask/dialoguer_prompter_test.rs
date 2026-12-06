use std::io::{self, Read as _};

use super::Prompter as _;
use super::dialoguer_prompter::DialoguerPrompter;
use super::process_device::ProcessDevice;
use crate::resource::tool::git;
use crate::test_support::fake_prompt_device::FakePromptDevice;
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::pseudo_terminal::pseudo_terminal;
use crate::{label, resource};

#[test]
fn empty_pick_picks_nothing_without_a_terminal() {
	let picked = DialoguerPrompter::new(ProcessDevice).pick(&[], PLAIN, &|| false);
	assert_eq!(format!("{picked:?}"), "Ok(None)");
}

#[test]
fn confirm_on_an_output_that_is_no_terminal_is_not_connected_and_restored() {
	let terminal = pseudo_terminal();
	let (mut drawn, output) = io::pipe().unwrap();
	let device = FakePromptDevice::new(terminal.slave().try_clone().unwrap(), output, usize::MAX);
	let mut prompter = DialoguerPrompter::new(device);
	let answer = prompter.confirm(&[resource::label(label!("clean"))], PLAIN, &|| false);
	assert_eq!(
		format!("{answer:?}"),
		"Err(Io(Custom { kind: NotConnected, error: \"not a terminal\" }))"
	);
	drop(prompter);
	let mut text = String::new();
	let _byte_count = drawn.read_to_string(&mut text).unwrap();
	assert_eq!(text, "\x1b[?7l\r\x1b[J\x1b[?7h\x1b[?25h");
}

#[test]
fn pick_on_a_failing_output_is_io() {
	let terminal = pseudo_terminal();
	let (_drawn, output) = io::pipe().unwrap();
	let device = FakePromptDevice::new(terminal.slave().try_clone().unwrap(), output, 1);
	let item_list = [git::branch("develop")];
	let answer = DialoguerPrompter::new(device).pick(&item_list, PLAIN, &|| false);
	assert!(
		matches!(&answer, Err(super::AskError::Io(error)) if error.kind() == io::ErrorKind::StorageFull),
		"{answer:?}"
	);
}

#[test]
fn confirm_without_a_terminal_input_is_io() {
	let (input, output) = io::pipe().unwrap();
	let device = FakePromptDevice::new(input, output, usize::MAX);
	let answer = DialoguerPrompter::new(device).confirm(&[], PLAIN, &|| false);
	assert!(
		matches!(&answer, Err(super::AskError::Io(error)) if error.raw_os_error().is_some()),
		"{answer:?}"
	);
}

#[test]
fn prompt_on_an_unwritable_output_is_io() {
	let terminal = pseudo_terminal();
	let (_drawn, output) = io::pipe().unwrap();
	let device = FakePromptDevice::new(terminal.slave().try_clone().unwrap(), output, 0);
	let mut prompter = DialoguerPrompter::new(device);
	let confirmed = prompter.confirm(&[], PLAIN, &|| false);
	let picked = prompter.pick(&[git::branch("develop")], PLAIN, &|| false);
	for answer in [format!("{confirmed:?}"), format!("{picked:?}")] {
		assert_eq!(answer, "Err(Io(Kind(StorageFull)))");
	}
}
