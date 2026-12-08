use toml::Value;

use crate::Origin;

const SECTION_SEPARATOR: char = '.';

pub(crate) fn show_text(
	entry_list: Vec<(&'static str, Value)>,
	origin_list: &[(&'static str, Origin)],
) -> String {
	document(entry_list.into_iter().map(|(key, value)| {
		let origin = origin_list
			.iter()
			.find(|&&(origin_key, _)| origin_key == key)
			.map_or(Origin::Default, |&(_, origin)| origin);
		let line = format!("{} = {value} # {}", name_of(key), origin.marker());
		(key, line)
	}))
}

pub(crate) fn template_text(entry_list: Vec<(&'static str, Value)>) -> String {
	document(
		entry_list
			.into_iter()
			.map(|(key, value)| (key, format!("# {} = {value}", name_of(key)))),
	)
}

fn document<L>(line_list: L) -> String
where
	L: Iterator<Item = (&'static str, String)>,
{
	let mut text = String::new();
	let mut current_section = "";
	for (key, line) in line_list {
		let section = section_of(key);
		if section != current_section {
			if !text.is_empty() {
				text.push('\n');
			}
			text.push_str(&section_header(section));
			current_section = section;
		}
		text.push_str(&line);
		text.push('\n');
	}
	text
}

fn name_of(key: &str) -> &str {
	key.split_once(SECTION_SEPARATOR)
		.map_or(key, |(_, name)| name)
}

fn section_header(section: &str) -> String {
	["[", section, "]\n"].concat()
}

fn section_of(key: &str) -> &str {
	key.split_once(SECTION_SEPARATOR)
		.map_or(key, |(section, _)| section)
}
