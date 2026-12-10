use std::path::Path;

use app::AppId;
use app::test_support::demo_app::DEMO;
use ui::test_support::failing_writer::FailingWriter;

use crate::render_bash;

const MY_APP: AppId = AppId {
	name: "my-app",
	..DEMO
};
const FIRST_EXTRA: &str = "first_extra() {\n\t:\n}\n";
const SECOND_EXTRA: &str = "second_extra() {\n\t:\n}\n";

fn rendered(app: AppId, complete_alias: &str, extra: &[&'static str]) -> String {
	let mut out = Vec::new();
	render_bash(app, Path::new(complete_alias), extra, &mut out).unwrap();
	String::from_utf8(out).unwrap()
}

#[test]
fn bash_registers_under_the_app_name() {
	insta::with_settings!({ prepend_module_to_snapshot => false }, {
		insta::assert_snapshot!("render_bash", rendered(MY_APP, "/store/complete_alias", &[]));
	});
}

#[test]
fn snippet_keeps_no_placeholder() {
	let script = rendered(MY_APP, "/x", &[]);
	assert!(!script.contains("__APP_"), "{script}");
}

#[test]
fn extra_snippets_follow_the_core_ones() {
	let script = rendered(DEMO, "/x", &[FIRST_EXTRA, SECOND_EXTRA]);
	let position_list = [
		"demo_register_alias_completion() {",
		FIRST_EXTRA,
		SECOND_EXTRA,
	]
	.map(|needle| script.find(needle));
	assert!(position_list.iter().all(Option::is_some), "{script}");
	assert!(position_list.is_sorted(), "{script}");
	assert!(script.ends_with(SECOND_EXTRA), "{script}");
}

#[test]
fn source_line_quotes_single_quote_and_space() {
	assert!(rendered(DEMO, "/a b/it's", &[]).contains("source '/a b/it'\\''s'\n"));
}

#[test]
fn failure_at_each_stage_is_error() {
	let core_len = rendered(DEMO, "/x", &[]).len();
	for accepted in 0..=core_len + FIRST_EXTRA.len() {
		let mut out = FailingWriter::after_byte(accepted);
		let rendered = render_bash(
			DEMO,
			Path::new("/x"),
			&[FIRST_EXTRA, SECOND_EXTRA],
			&mut out,
		);
		assert!(rendered.is_err(), "accepted {accepted}");
	}
}
