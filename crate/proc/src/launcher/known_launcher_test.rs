use std::cell::Cell;
use std::io;
use std::path::Path;

use super::known_launcher::KnownLauncher;

const SETSID: &str = "/demo/setsid";

#[test]
fn launcher_is_asked_once() {
	let known = KnownLauncher::new();
	let ask_count = Cell::new(0_u32);
	for _ in 0..3_u32 {
		let is_usable = known.is_usable(Path::new(SETSID), || {
			ask_count.set(ask_count.get() + 1);
			Ok(false)
		});
		assert!(!is_usable.unwrap());
	}
	assert_eq!(ask_count.get(), 1);
}

#[test]
fn each_launcher_has_its_own_answer() {
	let known = KnownLauncher::new();
	let answer = Cell::new(true);
	let ask = || Ok(answer.get());
	assert!(known.is_usable(Path::new(SETSID), ask).unwrap());
	answer.set(false);
	assert!(!known.is_usable(Path::new("/other/setsid"), ask).unwrap());
	assert!(known.is_usable(Path::new(SETSID), ask).unwrap());
}

#[test]
fn question_that_could_not_be_asked_is_asked_again() {
	let known = KnownLauncher::new();
	let refused = known
		.is_usable(Path::new(SETSID), || {
			Err(io::Error::from(io::ErrorKind::WouldBlock))
		})
		.unwrap_err();
	assert_eq!(refused.kind(), io::ErrorKind::WouldBlock);
	assert!(known.is_usable(Path::new(SETSID), || Ok(true)).unwrap());
}
