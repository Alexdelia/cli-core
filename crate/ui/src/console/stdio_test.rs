use std::io;

use super::stdio::{measured_size, size_poll};
use super::{Stdio, Terminal, UiEnv};
use crate::event::{Stream, TerminalSize};
use crate::test_support::captured::captured;
use crate::test_support::failing_writer::FailingWriter;
use crate::test_support::scripted_prompter::ScriptedPrompter;
use crate::test_support::shared_buffer::SharedBuffer;

#[test]
fn process_stdio_detects_the_same_terminal_each_time() {
	let env = UiEnv::default();
	let stdio = Stdio::process(&env);
	assert_eq!(*Stdio::process(&env).terminal(), *stdio.terminal());
}

#[test]
fn process_stdio_in_claude_code_cannot_ask() {
	let env = UiEnv {
		claude_code: true,
		..UiEnv::default()
	};
	assert!(!Stdio::process(&env).can_ask());
}

#[test]
fn given_terminal_is_kept_unchanged() {
	let terminal = Terminal {
		is_terminal: true,
		size: Some(TerminalSize { cols: 9, rows: 5 }),
		stderr_is_terminal: true,
	};
	let stdio = Stdio::new(Box::new(io::sink()), Box::new(io::sink()), terminal);
	assert_eq!(*stdio.terminal(), terminal);
	assert!(!stdio.can_ask());
	assert!(
		stdio
			.with_prompter(Box::new(ScriptedPrompter::new(Vec::new())))
			.can_ask()
	);
}

#[test]
fn diverted_stdout_lands_on_stderr_until_restored() {
	let mut captured = captured(None);
	captured.stdio.set_stdout_on_stderr(true);
	captured.stdio.write(Stream::Stdout, "a").unwrap();
	captured.stdio.set_stdout_on_stderr(false);
	captured.stdio.write(Stream::Stdout, "b").unwrap();
	assert_eq!(captured.out.text().unwrap(), "b");
	assert_eq!(captured.err.text().unwrap(), "a");
}

#[test]
fn failed_write_is_reported() {
	let mut stdio = Stdio::new(
		Box::new(FailingWriter::after(0)),
		Box::new(io::sink()),
		Terminal::default(),
	);
	let error = stdio.write(Stream::Stdout, "x").unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::StorageFull);
}

#[test]
fn debug_shows_the_terminal_only() {
	let stdio = Stdio::new(
		Box::new(io::sink()),
		Box::new(io::sink()),
		Terminal::default(),
	);
	assert_eq!(
		format!("{stdio:?}"),
		"Stdio { terminal: Terminal { is_terminal: false, size: None, stderr_is_terminal: false }, .. }"
	);
}

#[test]
fn pending_text_joins_per_stream_until_flushed() {
	let mut captured = captured(None);
	captured.stdio.write_unflushed(Stream::Stdout, "a");
	captured.stdio.write_unflushed(Stream::Stdout, "b");
	captured.stdio.write_unflushed(Stream::Stderr, "c");
	assert_eq!(captured.out.text().unwrap(), "");
	captured.stdio.write(Stream::Stdout, "!").unwrap();
	assert_eq!(captured.out.text().unwrap(), "ab!");
	assert_eq!(captured.err.text().unwrap(), "c");
	assert_eq!(captured.out.write_offset_list(), [0, 2]);
}

#[test]
fn measured_size_is_rows_then_columns() {
	assert_eq!(measured_size((24, 80)), TerminalSize { cols: 80, rows: 24 });
}

#[test]
fn process_stdio_polls_the_size_it_detected() {
	let env = UiEnv::default();
	let stdio = Stdio::process(&env);
	assert_eq!(stdio.size(), stdio.terminal().size);
	assert_eq!(*Stdio::process(&env).terminal(), *stdio.terminal());
}

#[test]
fn size_poll_measures_only_a_terminal() {
	assert_eq!(size_poll(false)(), None);
	assert_eq!(size_poll(true)(), None);
}

#[test]
fn given_terminal_size_is_polled_unchanged() {
	let terminal = Terminal {
		is_terminal: true,
		size: Some(TerminalSize { cols: 9, rows: 5 }),
		stderr_is_terminal: true,
	};
	let stdio = Stdio::new(Box::new(io::sink()), Box::new(io::sink()), terminal);
	assert_eq!(*stdio.terminal(), terminal);
	assert_eq!(stdio.size(), terminal.size);
}

#[test]
fn write_raw_after_a_failed_flush_writes_nothing() {
	let out = SharedBuffer::default();
	let mut stdio = Stdio::new(
		Box::new(FailingWriter::recording(0, out.clone())),
		Box::new(io::sink()),
		Terminal::default(),
	);
	stdio.write_unflushed(Stream::Stdout, "pending");
	let error = stdio.write_raw(b"raw").unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::StorageFull);
	assert_eq!(out.text().unwrap(), "");
}
