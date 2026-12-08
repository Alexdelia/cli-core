use toml::Value;

use crate::Origin;
use crate::render::{show_text, template_text};

fn entry_list() -> Vec<(&'static str, Value)> {
	vec![
		("greeting.name", Value::String("world".to_owned())),
		("run.age", Value::String("1d".to_owned())),
		("run.retry", Value::Integer(3)),
		("serve.port", Value::Integer(4000)),
	]
}

#[test]
fn template_comments_out_each_key_under_its_section() {
	assert_eq!(
		template_text(entry_list()),
		"[greeting]\n# name = \"world\"\n\n[run]\n# age = \"1d\"\n# retry = 3\n\n[serve]\n# port = 4000\n"
	);
}

#[test]
fn empty_entry_list_renders_nothing() {
	assert_eq!(template_text(Vec::new()), "");
	assert_eq!(show_text(Vec::new(), &[]), "");
}

#[test]
fn show_looks_origin_up_by_key_not_position() {
	let origin_list = [
		("serve.port", Origin::Default),
		("run.retry", Origin::File),
		("run.age", Origin::Default),
		("greeting.name", Origin::File),
	];
	assert_eq!(
		show_text(entry_list(), &origin_list),
		"[greeting]\nname = \"world\" # file\n\n[run]\nage = \"1d\" # default\nretry = 3 # file\n\n[serve]\nport = 4000 # default\n"
	);
}

#[test]
fn key_without_origin_is_default() {
	assert_eq!(
		show_text(entry_list().into_iter().take(1).collect(), &[]),
		"[greeting]\nname = \"world\" # default\n"
	);
}

#[test]
fn awkward_string_is_escaped() {
	let entry_list = vec![("store.dir", Value::String("/a\"b\\c".to_owned()))];
	let text = template_text(entry_list);
	assert_eq!(text, "[store]\n# dir = '/a\"b\\c'\n");
	let parsed: toml::Table = toml::from_str(&text.replace("# ", "")).unwrap();
	assert_eq!(parsed["store"]["dir"].as_str(), Some("/a\"b\\c"));
}
