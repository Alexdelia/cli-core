use std::io;
use std::os::fd::AsFd as _;

use rustix::io::Errno;
use rustix::termios::tcgetwinsize;
use ui::TerminalSize;

use super::pty_resize::{ignore_gone, resize_pty};
use crate::real::pty_pair::{OutputProcessing, PtyPair};

#[tokio::test]
async fn resize_sets_the_window_without_a_group() {
	let pair = PtyPair::open(None, OutputProcessing::Off).unwrap();
	let size = TerminalSize {
		rows: 30,
		cols: 100,
	};
	resize_pty(pair.master().as_fd(), None, false, size).unwrap();
	let set = tcgetwinsize(pair.slave()).unwrap();
	assert_eq!((set.ws_row, set.ws_col), (30, 100));
}

#[test]
fn only_a_gone_group_is_ignored() {
	assert_eq!(ignore_gone(Errno::SRCH), Ok(()));
	assert_eq!(ignore_gone(Errno::PERM), Err(Errno::PERM));
}

#[test]
fn resize_reports_a_descriptor_that_is_not_a_terminal() {
	let (reader, _writer) = io::pipe().unwrap();
	let size = TerminalSize {
		rows: 30,
		cols: 100,
	};
	let error = resize_pty(reader.as_fd(), None, false, size).unwrap_err();
	assert_eq!(error.raw_os_error(), Some(Errno::NOTTY.raw_os_error()));
}
