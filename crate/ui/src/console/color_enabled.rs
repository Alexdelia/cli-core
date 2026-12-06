use clap::ColorChoice;

use super::UiEnv;

#[must_use]
pub fn color_enabled(choice: Option<ColorChoice>, is_terminal: bool, env: &UiEnv) -> bool {
	match choice {
		Some(ColorChoice::Always) => true,
		Some(ColorChoice::Never) => false,
		Some(ColorChoice::Auto) | None => automatic(is_terminal, env),
	}
}

fn automatic(is_terminal: bool, env: &UiEnv) -> bool {
	!env.color.no_color
		&& (env.color.clicolor_force
			|| (!env.color.clicolor_off && !env.claude_code && is_terminal && !env.is_dumb()))
}
