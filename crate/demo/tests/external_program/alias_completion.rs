use crate::bash_session::{bash_session, completed};
use crate::scratch::Scratch;

const PRELUDE: &str = r#"
source <(demo shell init bash --complete-alias "$1")
shopt -s expand_aliases
"#;

const COMPLETE: &str = r#"
COMP_LINE=$3
COMP_POINT=${#COMP_LINE}
read -ra COMP_WORDS <<<"$COMP_LINE"
[[ $COMP_LINE == *' ' ]] && COMP_WORDS+=("")
COMP_CWORD=$((${#COMP_WORDS[@]} - 1))
[[ $(complete -p "${COMP_WORDS[0]}") =~ -F\ ([^\ ]+) ]]
"${BASH_REMATCH[1]}" "${COMP_WORDS[0]}" "${COMP_WORDS[COMP_CWORD]}" "${COMP_WORDS[COMP_CWORD - 1]}"
printf '%s\n' "${COMPREPLY[@]}"
"#;

fn completion_reply(alias_definition: &str, typed: &str) -> String {
	let scratch = Scratch::new();
	let script = format!(
		"source \"$2\"\n{PRELUDE}\n{alias_definition}\ndemo_register_alias_completion\n{COMPLETE}"
	);
	completed(&scratch, &script, typed)
}

#[test]
fn plain_alias_completes_like_command() {
	assert_eq!(completion_reply("alias dm=demo", "dm d"), "doctor\n");
}

#[test]
fn alias_with_baked_subcommand_completes_next_word() {
	let reply = completion_reply("alias dms='demo shell'", "dms ");
	let subcommand_list: Vec<&str> = reply
		.lines()
		.filter(|candidate| *candidate != "help" && !candidate.starts_with('-'))
		.collect();
	assert_eq!(subcommand_list, ["init"]);
}

#[test]
fn register_without_alias_is_silent() {
	let scratch = Scratch::new();
	let script = format!("{PRELUDE}\ndemo_register_alias_completion\n");
	let _assert = bash_session(&scratch, &script)
		.assert()
		.success()
		.stdout("")
		.stderr("");
}
