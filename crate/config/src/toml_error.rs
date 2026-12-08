use std::ops::Range;
use std::path::Path;

use toml::de::Error as TomlError;

use crate::ConfigError;

const UNKNOWN_FIELD: &str = "unknown field";
const INVALID_TYPE: &str = "invalid type";

pub(crate) fn config_error(error: &TomlError, text: &str, source_file: &Path) -> ConfigError {
	let span = error.span().unwrap_or_default();
	let file = source_file.to_path_buf();
	let line = line_of(text, &span);
	let message = error.message();
	if message.starts_with(UNKNOWN_FIELD) {
		ConfigError::UnknownKey {
			file,
			key: near(text, &span),
			line,
		}
	} else if message.starts_with(INVALID_TYPE) {
		ConfigError::WrongType {
			file,
			key: key_before(text, &span),
			line,
		}
	} else {
		ConfigError::Syntax { file, line }
	}
}

fn key_before(text: &str, span: &Range<usize>) -> String {
	text.get(..span.start)
		.and_then(|head| head.rsplit(['\n', '{', ',']).next())
		.unwrap_or_default()
		.trim_end()
		.trim_end_matches('=')
		.trim()
		.to_owned()
}

fn line_of(text: &str, span: &Range<usize>) -> usize {
	text.bytes()
		.take(span.start)
		.filter(|&byte| byte == b'\n')
		.count()
		.saturating_add(1)
}

fn near(text: &str, span: &Range<usize>) -> String {
	text.get(span.clone())
		.and_then(|slice| slice.lines().next())
		.unwrap_or_default()
		.trim()
		.to_owned()
}
