use std::ffi::OsString;

const WORD: &str = "--word";

pub(super) fn read_word_list(told_list: &[OsString]) -> (Vec<OsString>, &[OsString]) {
	let mut word_list = Vec::new();
	let mut rest = told_list;
	while let Some((word, after_word)) =
		without_option(rest, WORD).and_then(|given| given.split_first())
	{
		word_list.push(word.clone());
		rest = after_word;
	}
	(word_list, rest)
}

pub(super) fn told_word_list(word_list: &[OsString]) -> impl Iterator<Item = OsString> {
	word_list
		.iter()
		.flat_map(|word| [OsString::from(WORD), word.clone()])
}

pub(super) fn without_option<'list>(
	told_list: &'list [OsString],
	option: &str,
) -> Option<&'list [OsString]> {
	told_list
		.split_first()
		.filter(|told| told.0 == option)
		.map(|(_, rest)| rest)
}
