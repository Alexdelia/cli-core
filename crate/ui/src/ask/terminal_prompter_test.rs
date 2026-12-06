use super::terminal_prompter::terminal_prompter;

fn available(stdin: bool, stderr: bool, claude_code: bool) -> bool {
	terminal_prompter(stdin, stderr, claude_code).is_some()
}

#[test]
fn prompt_needs_stdin_and_stderr_on_a_terminal_outside_claude_code() {
	assert!(available(true, true, false));
	assert!(!available(false, true, false));
	assert!(!available(true, false, false));
	assert!(!available(true, true, true));
}
