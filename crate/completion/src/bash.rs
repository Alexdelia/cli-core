use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

use app::AppId;
use clap_complete::env::{Bash, EnvCompleter as _};

const COLON_WORD_COMPLETION: &str = include_str!("colon_word_completion.bash");
const REGISTER_ALIAS_COMPLETION: &str = include_str!("register_alias_completion.bash");
const COMPLETE_VARIABLE: &str = "COMPLETE";
const APP_NAME: &str = "__APP_NAME__";
const APP_FUNCTION: &str = "__APP_FUNCTION__";

pub fn render_bash(
	app: AppId,
	complete_alias: &Path,
	extra: &[&'static str],
	out: &mut dyn Write,
) -> io::Result<()> {
	Bash.write_registration(COMPLETE_VARIABLE, app.name, app.name, app.name, out)?;
	out.write_all(templated(COLON_WORD_COMPLETION, app).as_bytes())?;
	write_source(complete_alias, out)?;
	out.write_all(templated(REGISTER_ALIAS_COMPLETION, app).as_bytes())?;
	extra
		.iter()
		.try_for_each(|snippet| out.write_all(snippet.as_bytes()))
}

fn templated(snippet: &str, app: AppId) -> String {
	snippet
		.replace(APP_FUNCTION, &function_stem(app))
		.replace(APP_NAME, app.name)
}

fn write_source(complete_alias: &Path, out: &mut dyn Write) -> io::Result<()> {
	let mut line = b"source '".to_vec();
	for byte in complete_alias.as_os_str().as_bytes() {
		if *byte == b'\'' {
			line.extend_from_slice(b"'\\''");
		} else {
			line.push(*byte);
		}
	}
	line.extend_from_slice(b"'\n");
	out.write_all(&line)
}

fn function_stem(app: AppId) -> String {
	app.name.replace('-', "_")
}
