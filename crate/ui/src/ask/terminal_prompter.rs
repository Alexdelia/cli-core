use super::Prompter;
use super::dialoguer_prompter::DialoguerPrompter;
use super::process_device::ProcessDevice;

pub(crate) fn terminal_prompter(
	stdin_is_terminal: bool,
	stderr_is_terminal: bool,
	claude_code: bool,
) -> Option<Box<dyn Prompter>> {
	(stdin_is_terminal && stderr_is_terminal && !claude_code).then(process_prompter)
}

fn process_prompter() -> Box<dyn Prompter> {
	Box::new(DialoguerPrompter::new(ProcessDevice))
}
