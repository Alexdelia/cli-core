use super::notified::notified;
use crate::GlyphMode;
use crate::resource::Outcome;
use crate::test_support::shown::{ansi, markup, plain};

#[test]
fn notified_names_the_verdict_then_where_and_what() {
	assert_eq!(
		plain(notified(Outcome::Ok, Some("demo-1234"), "qa backend")),
		"notified OK demo-1234 qa backend"
	);
	assert_eq!(
		plain(notified(Outcome::Ko, None, "doctor")),
		"notified KO doctor"
	);
}

#[test]
fn notified_verdict_is_an_outcome_its_scope_a_name_and_its_command_a_command() {
	assert_eq!(
		ansi(
			GlyphMode::Ascii,
			notified(Outcome::Ko, Some("demo-1234"), "doctor")
		),
		"notified \u{1b}[31m\u{1b}[1mKO\u{1b}[0m \u{1b}[35m\u{1b}[1mdemo-1234\u{1b}[0m \u{1b}[1m\u{1b}[2mdoctor\u{1b}[0m"
	);
	assert_eq!(
		markup(notified(Outcome::Ko, Some("demo-1234"), "doctor")),
		"{notified}notified KO demo-1234 doctor{/}"
	);
}

#[test]
fn notified_scope_hides_control_character() {
	assert_eq!(
		plain(notified(Outcome::Ok, Some("a\nb"), "doctor")),
		"notified OK a\\nb doctor"
	);
}
