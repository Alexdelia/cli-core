use super::{LiveChoice, Mode, OutputOption, StreamColor, Terminal, UiEnv, color_enabled};
use crate::glyph::GlyphMode;
use crate::layout::LineShape;
use crate::theme::Theme;

#[must_use]
pub fn mode(
	option: &OutputOption,
	terminal: &Terminal,
	env: &UiEnv,
	theme: &'static Theme,
) -> Mode {
	let stdout_drawable = terminal.is_terminal && terminal.size.is_some();
	let live = !option.markup && live_enabled(option.live, stdout_drawable, env);
	let stderr_shape =
		if !option.markup && live_enabled(option.live, terminal.stderr_is_terminal, env) {
			LineShape::Terminal
		} else {
			LineShape::Log
		};
	Mode {
		color: stream_color(*option, *terminal, env),
		glyph: GlyphMode::detect(
			env.glyph.as_deref(),
			true,
			env.term.as_deref(),
			option.glyph,
		),
		live,
		markup: option.markup,
		stderr_shape,
		theme,
	}
}

fn stream_color(option: OutputOption, terminal: Terminal, env: &UiEnv) -> StreamColor {
	if option.markup {
		StreamColor::default()
	} else {
		StreamColor {
			stderr: color_enabled(option.color, terminal.stderr_is_terminal, env),
			stdout: color_enabled(option.color, terminal.is_terminal, env),
		}
	}
}

fn live_enabled(choice: Option<LiveChoice>, on_terminal: bool, env: &UiEnv) -> bool {
	match choice {
		Some(LiveChoice::Always) => true,
		Some(LiveChoice::Never) => false,
		Some(LiveChoice::Auto) | None => on_terminal && !env.is_dumb() && !env.claude_code,
	}
}
