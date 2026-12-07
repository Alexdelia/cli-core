use clap::Command;

pub fn assert_every_argument_is_documented(command: &Command) {
	assert_eq!(
		undocumented(command),
		Vec::<String>::new(),
		"arguments and subcommands without help"
	);
}

pub fn assert_help_is_lowercase(command: &Command) {
	let wrong: Vec<String> = own_text(command)
		.into_iter()
		.filter(|text| !is_lowercase_start(text))
		.collect();
	assert_eq!(
		wrong,
		Vec::<String>::new(),
		"help text starting uppercase or ending with a period"
	);
}

pub(super) fn is_lowercase_start(text: &str) -> bool {
	!text.ends_with('.')
		&& text
			.split("\n\n")
			.all(|paragraph| !paragraph.starts_with(char::is_uppercase))
}

pub(super) fn own_text(command: &Command) -> Vec<String> {
	let command_text = [
		command.get_about(),
		command.get_long_about(),
		command.get_after_help(),
		command.get_after_long_help(),
	]
	.into_iter()
	.flatten()
	.map(ToString::to_string);
	let argument_text = command.get_arguments().flat_map(|argument| {
		let value_help = argument
			.get_possible_values()
			.into_iter()
			.filter_map(|value| value.get_help().map(ToString::to_string));
		[argument.get_help(), argument.get_long_help()]
			.into_iter()
			.flatten()
			.map(ToString::to_string)
			.chain(value_help)
			.collect::<Vec<_>>()
	});
	let nested = command
		.get_subcommands()
		.filter(|subcommand| subcommand.get_name() != "help")
		.flat_map(own_text);
	command_text.chain(argument_text).chain(nested).collect()
}

pub(super) fn undocumented(command: &Command) -> Vec<String> {
	let bare_argument = command
		.get_arguments()
		.filter(|argument| argument.get_help().is_none())
		.map(|argument| format!("{} {}", command.get_name(), argument.get_id()));
	let bare_subcommand = command
		.get_subcommands()
		.filter(|subcommand| subcommand.get_about().is_none())
		.map(|subcommand| subcommand.get_name().to_owned());
	let bare_nested = command.get_subcommands().flat_map(undocumented);
	bare_argument
		.chain(bare_subcommand)
		.chain(bare_nested)
		.collect()
}
