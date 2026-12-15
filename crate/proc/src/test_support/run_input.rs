use std::io::{self, Write};

use ui::{RunHeaderInput, Stdio, Terminal, label};

pub(crate) use ui::test_support::preset_mode::PLAIN;

pub(crate) fn header() -> RunHeaderInput {
	RunHeaderInput {
		process: label!("exec"),
		argv: vec!["demo".to_owned(), "exec".to_owned()],
		cwd: "/home".to_owned(),
		pid: 4242,
		version: "0.1.0".to_owned(),
		#[cfg(feature = "report")]
		report_mode: false,
		scope: None,
	}
}

pub(crate) fn stdio(out: Box<dyn Write + Send>) -> Stdio {
	Stdio::new(out, Box::new(io::sink()), Terminal::default())
}
