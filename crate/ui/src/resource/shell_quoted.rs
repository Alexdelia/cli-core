use std::borrow::Cow;

use super::visible_text::visible;

pub(crate) fn shell_quoted(argv: &[String]) -> String {
	argv.iter()
		.map(|argument| {
			let quoted = shlex::try_quote(argument).unwrap_or(Cow::Borrowed(argument));
			visible(&quoted).into_owned()
		})
		.collect::<Vec<_>>()
		.join(" ")
}
