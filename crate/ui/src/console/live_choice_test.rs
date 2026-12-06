use clap::ValueEnum as _;

use super::LiveChoice;

#[test]
fn live_choice_value_is_a_flag_value_in_help_order() {
	let shown_list: Vec<(String, String)> = LiveChoice::value_variants()
		.iter()
		.filter_map(LiveChoice::to_possible_value)
		.map(|value| {
			(
				value.get_name().to_owned(),
				value.get_help().map_or_default(ToString::to_string),
			)
		})
		.collect();
	assert_eq!(
		shown_list,
		[
			(
				"auto".to_owned(),
				"live view on a sized terminal".to_owned()
			),
			("always".to_owned(), "live view even into a pipe".to_owned()),
			("never".to_owned(), "never draw the live view".to_owned()),
		]
	);
	assert_eq!(LiveChoice::from_str("never", false), Ok(LiveChoice::Never));
}
