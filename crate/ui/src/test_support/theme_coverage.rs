use std::collections::BTreeSet;

use super::leaf_path_violation::leaf_path_violation_list;
use crate::{Fragment, Span, Theme};

pub fn theme_coverage(
	theme: &Theme,
	sample_list: &[(&str, Fragment)],
	plain_key_list: &[&str],
	leaf_path_list: &[&str],
) {
	let sampled_key_set = sampled_key_set(sample_list);
	let violation_list: Vec<String> = unsampled_key_list(theme, &sampled_key_set)
		.into_iter()
		.chain(unthemed_key_list(theme, &sampled_key_set, plain_key_list))
		.chain(leaf_path_violation_list(sample_list, leaf_path_list))
		.collect();
	assert!(
		violation_list.is_empty(),
		"theme coverage broken:\n{}",
		violation_list.join("\n")
	);
}

fn sampled_key_set(sample_list: &[(&str, Fragment)]) -> BTreeSet<String> {
	sample_list
		.iter()
		.flat_map(|sample| sample.1.span_list().to_vec())
		.map(span_key)
		.collect()
}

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

fn unsampled_key_list(theme: &Theme, sampled_key_set: &BTreeSet<String>) -> Vec<String> {
	theme
		.entry_list()
		.into_iter()
		.map(|entry| entry.key.as_str())
		.filter(|key| !sampled_key_set.contains(*key))
		.map(|key| format!("{key} has no sample"))
		.collect()
}

fn unthemed_key_list(
	theme: &Theme,
	sampled_key_set: &BTreeSet<String>,
	plain_key_list: &[&str],
) -> Vec<String> {
	sampled_key_set
		.iter()
		.filter(|key| theme.entry(key).is_none() && !plain_key_list.contains(&key.as_str()))
		.map(|key| format!("{key} is sampled but neither themed nor plain"))
		.collect()
}
