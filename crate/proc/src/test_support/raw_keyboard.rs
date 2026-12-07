use std::cell::Cell;
use std::fs::File;
use std::io::{self, Read as _};
use std::os::fd::OwnedFd;

use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
use rustix::io::write;
use rustix::termios::{LocalModes, tcgetattr};

use tokio::task::yield_now;

use super::until::{ending, until};
use crate::real::pty_pair::{OutputProcessing, open_terminal};
use crate::runner::LocalFuture;

pub(crate) fn keyboard() -> (OwnedFd, OwnedFd) {
	open_terminal(None, OutputProcessing::On).unwrap()
}

pub(crate) fn cooked(master: &OwnedFd) -> bool {
	tcgetattr(master)
		.unwrap()
		.local_modes
		.contains(LocalModes::ICANON | LocalModes::ECHO)
}

pub(crate) fn until_raw<'keyboard>(
	master: &'keyboard OwnedFd,
	ended: &'keyboard Cell<bool>,
) -> LocalFuture<'keyboard, ()> {
	until(move || !cooked(master) || ended.get())
}

pub(crate) fn child_input() -> (File, OwnedFd) {
	let (pipe_reader, writer) = io::pipe().unwrap();
	let reader = OwnedFd::from(pipe_reader);
	let status = fcntl_getfl(&reader).unwrap();
	fcntl_setfl(&reader, status | OFlags::NONBLOCK).unwrap();
	(File::from(reader), OwnedFd::from(writer))
}

pub(crate) fn forwarded(mut source: &File) -> Option<Vec<u8>> {
	let mut chunk = [0; 64];
	source
		.read(&mut chunk)
		.ok()
		.map(|count| chunk[..count].to_vec())
}

pub(crate) fn pressing<'keyboard, T>(
	master: &'keyboard OwnedFd,
	key: &'keyboard [u8],
	task: impl Future<Output = T> + 'keyboard,
) -> LocalFuture<'keyboard, T>
where
	T: 'keyboard,
{
	Box::pin(async move {
		let ended = Cell::new(false);
		let ending_task = ending(&ended, task);
		let typing = async {
			until_raw(master, &ended).await;
			let _written = write(master, key).unwrap();
			until(|| ended.get()).await;
		};
		tokio::join!(ending_task, typing).0
	})
}

pub(crate) fn occurrence_count(haystack: &[u8], needle: &[u8]) -> usize {
	haystack
		.windows(needle.len())
		.filter(|window| *window == needle)
		.count()
}

pub(crate) fn press_all<'keyboard>(
	master: &'keyboard OwnedFd,
	key: &'keyboard [u8],
) -> LocalFuture<'keyboard, ()> {
	Box::pin(async move {
		let mut rest = key;
		while !rest.is_empty() {
			let written = write(master, rest).unwrap_or(0);
			rest = &rest[written..];
			yield_now().await;
		}
	})
}
