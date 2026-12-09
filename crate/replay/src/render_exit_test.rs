use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use app::Exit;
use ui::test_support::captured_on::captured_on;
use ui::test_support::preset_mode::PLAIN;
use ui::{RenderError, Terminal};

use crate::render_exit::render_exit;

fn rendered(result: Result<(), RenderError>) -> (Exit, String) {
	let mut captured = captured_on(Terminal::default());
	let exit = render_exit(result, &mut captured.stdio, PLAIN);
	(exit, captured.err.text().unwrap())
}

#[test]
fn rendered_list_is_ok() {
	assert_eq!(rendered(Ok(())), (Exit::Ok, String::new()));
}

#[test]
fn broken_pipe_ends_quietly() {
	let broken = RenderError::Write(Arc::new(io::Error::from(io::ErrorKind::BrokenPipe)));
	assert_eq!(rendered(Err(broken)), (Exit::IoError, String::new()));
}

#[test]
fn other_render_error_is_reported() {
	let corrupt = RenderError::Decode {
		event_file: PathBuf::from("/runs/a/events.jsonl"),
		line: 3,
	};
	let (exit, err) = rendered(Err(corrupt));
	assert_eq!(exit, Exit::DataError);
	assert!(
		err.starts_with("error: invalid record at line 3 of "),
		"{err}"
	);
}
