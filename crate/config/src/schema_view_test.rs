use std::path::Path;

use app::test_support::demo_app::DEMO;
use toml::{Table, Value};

use crate::test_support::demo_schema::DemoSchema;
use crate::test_support::sandbox::Sandbox;
use crate::test_support::unresolvable_schema::{STORE_PLACEHOLDER, UnresolvableSchema, no_default};
use crate::{ConfigError, ConfigView as _, Schema, SchemaView, load};

const LABEL_KEY: &str = "greeting.label";

#[derive(Debug)]
struct LabelSchema(String);

impl Schema for LabelSchema {
	type Env = String;
	type Raw = Table;

	fn default_entry_list(env: &String) -> Vec<(&'static str, Value)> {
		vec![(LABEL_KEY, Value::String(env.clone()))]
	}

	fn entry_list(&self) -> Vec<(&'static str, Value)> {
		vec![(LABEL_KEY, Value::String(self.0.clone()))]
	}

	fn resolve(_raw: Table, _file: &Path, env: &String) -> Result<Self, ConfigError> {
		Ok(Self(env.clone()))
	}
}

fn uncommented(text: &str) -> String {
	text.lines()
		.map(|line| line.strip_prefix("# ").unwrap_or(line))
		.collect::<Vec<_>>()
		.join("\n")
}

#[test]
fn template_comes_from_the_default_entry_list() {
	assert_eq!(
		SchemaView::<DemoSchema>::new(()).template(),
		"[greeting]\n# name = \"world\"\n\n[run]\n# age = \"1d\"\n"
	);
}

#[test]
fn template_round_trips_to_default() {
	let sandbox = Sandbox::new().unwrap();
	let view = SchemaView::<DemoSchema>::new(());
	sandbox.write(&uncommented(&view.template())).unwrap();
	assert_eq!(
		load::<DemoSchema>(DEMO, &sandbox.env, &()).unwrap().config,
		DemoSchema::default()
	);
}

#[test]
fn show_output_parses_back_to_the_same_config() {
	let sandbox = Sandbox::new().unwrap();
	sandbox.write("[run]\nage = \"36h\"\n").unwrap();
	let view = SchemaView::<DemoSchema>::new(());
	let before = load::<DemoSchema>(DEMO, &sandbox.env, &()).unwrap().config;
	sandbox
		.write(&view.show(DEMO, &sandbox.env).unwrap())
		.unwrap();
	assert_eq!(
		load::<DemoSchema>(DEMO, &sandbox.env, &()).unwrap().config,
		before
	);
}

#[test]
fn show_reports_the_load_error() {
	let sandbox = Sandbox::new().unwrap();
	sandbox.write("[run]\nage = = 1\n").unwrap();
	assert_eq!(
		SchemaView::<DemoSchema>::new(()).show(DEMO, &sandbox.env),
		Err(ConfigError::Syntax {
			file: sandbox.file.clone(),
			line: 2
		})
	);
}

#[test]
fn schema_env_reaches_template_and_show() {
	let sandbox = Sandbox::new().unwrap();
	let view = SchemaView::<LabelSchema>::new("from env".to_owned());
	assert_eq!(view.template(), "[greeting]\n# label = \"from env\"\n");
	assert_eq!(
		view.show(DEMO, &sandbox.env).unwrap(),
		"[greeting]\nlabel = \"from env\" # default\n"
	);
}

#[test]
fn schema_view_debug_shows_its_env() {
	let view = SchemaView::<LabelSchema>::new("from env".to_owned());
	assert!(format!("{view:?}").contains("from env"));
}

#[test]
fn template_of_an_unresolvable_schema_keeps_a_placeholder_line() {
	let sandbox = Sandbox::new().unwrap();
	let view = SchemaView::<UnresolvableSchema>::new(());
	assert!(
		view.template()
			.contains(&format!("# dir = \"{STORE_PLACEHOLDER}\"\n")),
		"{}",
		view.template()
	);
	assert_eq!(view.show(DEMO, &sandbox.env), Err(no_default()));
	assert_eq!(
		UnresolvableSchema.entry_list(),
		UnresolvableSchema::default_entry_list(&())
	);
}
