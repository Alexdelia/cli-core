use std::collections::BTreeSet;

use crate::test_support::{self, core_sample_list, feature_sample_list, sample_list};
use crate::{Fragment, Span, THEME};

const PLAIN_KEY_LIST: &[&str] = &[
	"age.gap",
	"child_tail.line",
	"diagnostic.message",
	"duration.gap",
	"env.equals",
	"env.unset",
	"git.date",
	"git.subject",
	"notified.word",
	"pick.gap",
	"prompt.bar",
	"prompt.bracket",
	"ready.word",
];

fn span_key(span: Span) -> String {
	let style = match span {
		Span::Mark { style } | Span::Pad { style } | Span::Prefix { style } => style,
		Span::Text {
			style,
			text: _shown,
		} => style,
	};
	style.as_str().to_owned()
}

#[test]
fn catalog_core() {
	insta::with_settings!({ prepend_module_to_snapshot => false }, {
		insta::assert_snapshot!(
			"catalog_core",
			test_support::catalog(&THEME, &core_sample_list())
		);
	});
}

#[test]
fn catalog_feature() {
	insta::with_settings!({ prepend_module_to_snapshot => false }, {
		insta::assert_snapshot!(
			"catalog_feature",
			test_support::catalog(&THEME, &feature_sample_list())
		);
	});
}

#[test]
fn every_theme_key_has_a_sample() {
	let sampled: BTreeSet<String> = sample_list()
		.into_iter()
		.flat_map(|sample| sample.1.span_list().to_vec())
		.map(span_key)
		.collect();
	let unsampled: Vec<&str> = THEME
		.entry_list()
		.into_iter()
		.map(|entry| entry.key.as_str())
		.filter(|key| !sampled.contains(*key))
		.collect();
	assert!(unsampled.is_empty(), "no sample shows {unsampled:?}");
}

#[test]
fn every_sampled_key_is_themed_or_plain() {
	let unthemed: BTreeSet<String> = sample_list()
		.into_iter()
		.flat_map(|sample| sample.1.span_list().to_vec())
		.map(span_key)
		.filter(|key| THEME.entry(key).is_none() && !PLAIN_KEY_LIST.contains(&key.as_str()))
		.collect();
	assert!(
		unthemed.is_empty(),
		"neither themed nor plain: {unthemed:?}"
	);
}

#[test]
fn every_sample_survives_json_roundtrip() {
	for (name, fragment) in sample_list() {
		let encoded = serde_json::to_string(&fragment).unwrap();
		assert_eq!(
			serde_json::from_str::<Fragment>(&encoded).unwrap(),
			fragment.redacted(),
			"{name}: {encoded}"
		);
	}
}

#[test]
fn every_sample_name_is_unique() {
	let sample_list = sample_list();
	let name_set: BTreeSet<&str> = sample_list.iter().map(|sample| sample.0).collect();
	assert_eq!(name_set.len(), sample_list.len());
}
