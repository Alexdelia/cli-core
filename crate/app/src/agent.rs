use std::ffi::OsString;

const CLAUDE_CODE_VARIABLE: &str = "CLAUDECODE";
const AGENT_VARIABLE_LIST: [&str; 7] = [
	"AI_AGENT",
	"CLAUDE_CODE",
	"CODEX_CI",
	"CODEX_THREAD_ID",
	"CURSOR_AGENT",
	"GEMINI_CLI",
	"OPENCODE",
];

pub(crate) fn runs_under_agent(lookup: &dyn Fn(&str) -> Option<OsString>) -> bool {
	lookup(CLAUDE_CODE_VARIABLE).is_some()
		|| AGENT_VARIABLE_LIST
			.into_iter()
			.any(|name| lookup(name).is_some_and(|value| !value.is_empty()))
}
