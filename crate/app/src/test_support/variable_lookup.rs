use std::collections::HashMap;
use std::ffi::OsString;

pub fn variable_lookup(
	variable_list: &[(&str, &str)],
) -> impl Fn(&str) -> Option<OsString> + use<> {
	let variable_map: HashMap<String, OsString> = variable_list
		.iter()
		.map(|&(name, value)| (name.to_owned(), OsString::from(value)))
		.collect();
	move |name| variable_map.get(name).cloned()
}
