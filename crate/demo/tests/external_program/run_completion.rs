use std::fs;

use crate::bash_session::completed;
use crate::scratch::Scratch;

const COMPLETE_SPLIT_AT_WORD_BREAK: &str = r#"
source "$2"
source <(demo shell init bash --complete-alias "$1")
shopt -s expand_aliases
alias dr='demo replay'
demo_register_alias_completion
[[ $COMP_WORDBREAKS == *:* ]] || exit 3
COMP_LINE=$3
COMP_POINT=${#COMP_LINE}
read -ra COMP_WORDS <<<"${COMP_LINE//:/ : }"
[[ $COMP_LINE == *' ' ]] && COMP_WORDS+=("")
COMP_CWORD=$((${#COMP_WORDS[@]} - 1))
cur=${COMP_WORDS[COMP_CWORD]##*:}
[[ $(complete -p "${COMP_WORDS[0]}") =~ -F\ ([^\ ]+) ]]
"${BASH_REMATCH[1]}" "${COMP_WORDS[0]}" "$cur" "${COMP_WORDS[COMP_CWORD - 1]}"
printf '%s\n' "${COMPREPLY[@]/#/${3%"$cur"}}"
"#;

const NEWEST: &str = "2026-12-31T23:59:59+02:00_exec_4242";
const OTHER_LIST: [&str; 2] = [
	"2026-12-31T23:00:00+02:00_exec_1",
	"2026-12-31T22:59:59+02:00_exec_2",
];

fn recorded_scratch() -> Scratch {
	let scratch = Scratch::new();
	let root = scratch.app_root().join("log");
	for name in OTHER_LIST.iter().chain([&NEWEST]) {
		fs::create_dir_all(root.join(name)).unwrap();
	}
	scratch
}

#[test]
fn run_completion_completes_colon_name() {
	let scratch = recorded_scratch();
	let expected = format!("demo replay {NEWEST}\n");
	for typed in [
		"demo replay 2026-12-31T23:5",
		"demo replay 2026-12-31T23:59:",
		"demo replay 2026-12-31T23:59:59+02:00_e",
	] {
		assert_eq!(
			completed(&scratch, COMPLETE_SPLIT_AT_WORD_BREAK, typed),
			expected,
			"{typed}"
		);
	}
}

#[test]
fn run_completion_completes_colon_name_through_alias() {
	let scratch = recorded_scratch();
	let expected = format!("dr {NEWEST}\n");
	for typed in ["dr 2026-12-31T23:5", "dr 2026-12-31T23:59:"] {
		assert_eq!(
			completed(&scratch, COMPLETE_SPLIT_AT_WORD_BREAK, typed),
			expected,
			"{typed}"
		);
	}
}

#[test]
fn run_completion_offers_newest_first() {
	let scratch = recorded_scratch();
	let expected = [NEWEST, OTHER_LIST[0], OTHER_LIST[1]]
		.map(|name| format!("demo report {name}\n"))
		.concat();
	assert_eq!(
		completed(&scratch, COMPLETE_SPLIT_AT_WORD_BREAK, "demo report 2026"),
		expected
	);
}

#[test]
fn report_completion_offers_process_name() {
	let scratch = recorded_scratch();
	assert_eq!(
		completed(&scratch, COMPLETE_SPLIT_AT_WORD_BREAK, "demo report e"),
		"demo report exec\n"
	);
}
