use std::io;
use std::path::PathBuf;
use std::ptr;

use proc::{Program, SpawnError};
use ui::test_support::captured::captured;
use ui::test_support::run_input::START;
use ui::{THEME, Theme};

use crate::Context;
use crate::test_support::sandbox::Sandbox;
use clock::Clock as _;

static REBORROWED_THEME: Theme = Theme {
	base: Some(&THEME),
	own_entry_list: &[],
};
const REBORROWED_BINARY: &str = "/reborrowed/demo";

#[test]
fn context_reborrow_keeps_every_field() {
	let sandbox = Sandbox::new().unwrap();
	let mut live = captured(Some((24, 80)));
	let mut context = Context {
		binary: || Ok(PathBuf::from(REBORROWED_BINARY)),
		detach: &|_| {
			Err(SpawnError::other(io::Error::from(
				io::ErrorKind::Unsupported,
			)))
		},
		runtime: || Err(io::Error::from(io::ErrorKind::OutOfMemory)),
		terminate: &|_| Err(io::Error::from(io::ErrorKind::Interrupted)),
		theme: &REBORROWED_THEME,
		..sandbox.context(&mut live.stdio)
	};
	let reborrowed = context.reborrowed();
	assert_overrides_kept(&reborrowed);
	assert_sandbox_kept(&reborrowed, &sandbox);
	assert_eq!(reborrowed.stdio.terminal().size.unwrap().cols, 80);
}

fn assert_overrides_kept(reborrowed: &Context<'_>) {
	assert_eq!(
		(reborrowed.binary)().unwrap(),
		PathBuf::from(REBORROWED_BINARY)
	);
	assert_eq!((reborrowed.clock)().now().as_second(), START.as_second());
	assert_eq!(
		(reborrowed.detach)(&Program::new("demo", "/"))
			.unwrap_err()
			.source
			.kind(),
		io::ErrorKind::Unsupported
	);
	assert_eq!(
		(reborrowed.runtime)().unwrap_err().kind(),
		io::ErrorKind::OutOfMemory
	);
	assert_eq!(
		(reborrowed.terminate)(1).unwrap_err().kind(),
		io::ErrorKind::Interrupted
	);
	assert!(ptr::eq(reborrowed.theme, &raw const REBORROWED_THEME));
}

fn assert_sandbox_kept(reborrowed: &Context<'_>, sandbox: &Sandbox) {
	assert!(ptr::eq(reborrowed.env, &raw const sandbox.env));
	assert!(ptr::eq(
		reborrowed.pre_session,
		&raw const sandbox.pre_session
	));
	assert!(ptr::addr_eq(
		reborrowed.run_setting,
		&raw const sandbox.run_setting
	));
	assert!(ptr::addr_eq(reborrowed.runner, &raw const sandbox.runner));
	assert!(ptr::addr_eq(
		reborrowed.signal_source,
		&raw const sandbox.signal_source
	));
}

#[test]
fn context_debug_names_the_context_and_its_env() {
	let sandbox = Sandbox::new().unwrap();
	let mut live = captured(None);
	let context = sandbox.context(&mut live.stdio);
	let text = format!("{context:?}");
	assert!(text.starts_with("Context { env: Environment"), "{text}");
}
