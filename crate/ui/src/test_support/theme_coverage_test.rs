use super::demo_leaf::{DemoLeaf, DemoMissing, DemoSecret, DemoState};
use super::demo_theme::{DEMO_APP, DEMO_BASE};
use super::{LEAF_PATH_LIST, PLAIN_KEY_LIST, sample_list, theme_coverage};
use crate::resource::Ready;
use crate::{Fragment, Leaf as _, THEME};

const DEMO_PATH_LIST: &[&str] = &["demo", "demo_secret", "demo_state"];

fn demo_sample_list() -> Vec<(&'static str, Fragment)> {
	vec![
		("demo", DemoLeaf::new("x").into()),
		("demo_secret", DemoSecret::new("pw-fake").into()),
		("demo_state.idle", DemoState::Idle.into()),
		("demo_state.ok", DemoState::Ok.into()),
		("demo_state.ready", DemoState::Ready.into()),
	]
}

fn with_missing() -> Vec<(&'static str, Fragment)> {
	[
		demo_sample_list(),
		vec![("demo_missing", DemoMissing.into())],
	]
	.concat()
}

#[test]
fn theme_coverage_accepts_a_covered_theme() {
	theme_coverage(&DEMO_BASE, &demo_sample_list(), &[], DEMO_PATH_LIST);
	theme_coverage(
		&DEMO_BASE,
		&with_missing(),
		&["demo.missing"],
		&[DEMO_PATH_LIST, &["demo_missing"]].concat(),
	);
}

#[test]
#[should_panic(expected = "theme coverage broken:\ndemo.app_only has no sample")]
fn theme_coverage_rejects_an_unsampled_theme_key() {
	theme_coverage(&DEMO_APP, &demo_sample_list(), &[], DEMO_PATH_LIST);
}

#[test]
#[should_panic(expected = "demo.missing is sampled but neither themed nor plain")]
fn theme_coverage_rejects_an_unthemed_sampled_key() {
	theme_coverage(
		&DEMO_BASE,
		&with_missing(),
		&[],
		&[DEMO_PATH_LIST, &["demo_missing"]].concat(),
	);
}

#[test]
#[should_panic(expected = "demo is the path of two leaves")]
fn theme_coverage_rejects_two_leaves_on_one_path() {
	theme_coverage(
		&DEMO_BASE,
		&demo_sample_list(),
		&[],
		&[DEMO_PATH_LIST, &["demo"]].concat(),
	);
}

#[test]
#[should_panic(expected = "theme coverage broken:\nready is the path of two leaves")]
fn theme_coverage_rejects_an_app_leaf_on_a_core_path() {
	theme_coverage(
		&THEME,
		&sample_list(),
		PLAIN_KEY_LIST,
		&[LEAF_PATH_LIST, &[Ready::PATH]].concat(),
	);
}

#[test]
#[should_panic(expected = "demo_secret is sampled but not a listed leaf")]
fn theme_coverage_rejects_a_sampled_path_not_listed() {
	theme_coverage(
		&DEMO_BASE,
		&demo_sample_list(),
		&[],
		&["demo", "demo_state"],
	);
}

#[test]
#[should_panic(expected = "demo_span is a listed leaf without a sample")]
fn theme_coverage_rejects_a_listed_leaf_without_sample() {
	theme_coverage(
		&DEMO_BASE,
		&demo_sample_list(),
		&[],
		&[DEMO_PATH_LIST, &["demo_span"]].concat(),
	);
}
