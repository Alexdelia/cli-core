use std::collections::BTreeSet;

use crate::test_support::{
	self, LEAF_PATH_LIST, PLAIN_KEY_LIST, core_sample_list, feature_sample_list, sample_list,
	theme_coverage,
};
use crate::{Fragment, THEME};

#[cfg(not(feature = "report"))]
#[test]
fn catalog_core() {
	insta::with_settings!({ prepend_module_to_snapshot => false }, {
		insta::assert_snapshot!(
			"catalog_core",
			test_support::catalog(&THEME, &core_sample_list())
		);
	});
}

#[cfg(feature = "report")]
#[test]
fn catalog_core_report() {
	insta::with_settings!({ prepend_module_to_snapshot => false }, {
		insta::assert_snapshot!(
			"catalog_core_report",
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
fn core_theme_coverage() {
	theme_coverage(&THEME, &sample_list(), PLAIN_KEY_LIST, LEAF_PATH_LIST);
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
