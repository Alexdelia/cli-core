use crate::agent::runs_under_agent;
use crate::test_support::variable_lookup::variable_lookup;

#[test]
fn each_agent_variable_with_a_value_counts() {
	for name in [
		"AI_AGENT",
		"CLAUDECODE",
		"CLAUDE_CODE",
		"CODEX_CI",
		"CODEX_THREAD_ID",
		"CURSOR_AGENT",
		"GEMINI_CLI",
		"OPENCODE",
	] {
		assert!(runs_under_agent(&variable_lookup(&[(name, "1")])), "{name}");
	}
}

#[test]
fn only_claudecode_counts_when_empty() {
	assert!(runs_under_agent(&variable_lookup(&[("CLAUDECODE", "")])));
	for name in [
		"AI_AGENT",
		"CLAUDE_CODE",
		"CODEX_CI",
		"CODEX_THREAD_ID",
		"CURSOR_AGENT",
		"GEMINI_CLI",
		"OPENCODE",
	] {
		assert!(!runs_under_agent(&variable_lookup(&[(name, "")])), "{name}");
	}
}

#[test]
fn no_agent_variable_is_no_agent() {
	assert!(!runs_under_agent(&variable_lookup(&[("TERM", "xterm")])));
}
