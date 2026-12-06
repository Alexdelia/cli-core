use crate::{ShownColor, Theme, ThemeEntry};

pub fn theme_meaning(theme: &Theme) {
	let entry_list = theme.entry_list();
	let violation_list: Vec<String> = entry_list
		.iter()
		.filter_map(|entry| color_violation(entry))
		.chain(pair_violation_list(&entry_list))
		.collect();
	assert!(
		violation_list.is_empty(),
		"theme meaning broken:\n{}",
		violation_list.join("\n")
	);
}

fn color_violation(entry: &ThemeEntry) -> Option<String> {
	let shown = ShownColor::of(entry);
	entry
		.meaning
		.color()
		.filter(|expected| *expected != shown)
		.map(|expected| {
			format!(
				"{} means {:?} but shows {shown:?}, not {expected:?}",
				entry.key.as_str(),
				entry.meaning
			)
		})
}

fn pair_violation_list(entry_list: &[&ThemeEntry]) -> Vec<String> {
	let mut violation_list = Vec::new();
	let mut rest = entry_list;
	while let Some((entry, tail)) = rest.split_first() {
		violation_list.extend(
			tail.iter()
				.filter_map(|other| meaning_violation(entry, other)),
		);
		violation_list.extend(
			tail.iter()
				.filter_map(|other| glyph_violation(entry, other)),
		);
		rest = tail;
	}
	violation_list
}

fn meaning_violation(entry: &ThemeEntry, other: &ThemeEntry) -> Option<String> {
	let shown = ShownColor::of(entry);
	let other_shown = ShownColor::of(other);
	(entry.meaning == other.meaning && shown != other_shown).then(|| {
		format!(
			"{} and {} mean {:?} but show {shown:?} and {other_shown:?}",
			entry.key.as_str(),
			other.key.as_str(),
			entry.meaning
		)
	})
}

fn glyph_violation(entry: &ThemeEntry, other: &ThemeEntry) -> Option<String> {
	let sibling = entry.key.group() == other.key.group();
	entry
		.mark
		.nerd
		.filter(|nerd| sibling && other.mark.nerd == Some(nerd))
		.map(|nerd| {
			format!(
				"{} and {} share the glyph {nerd:?}",
				entry.key.as_str(),
				other.key.as_str()
			)
		})
}
