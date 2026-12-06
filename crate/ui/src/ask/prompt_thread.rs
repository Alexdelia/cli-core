use std::io;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use nix::sys::signal::{SigSet, Signal};

use super::AskError;

const HANDLED_SIGNAL_LIST: [Signal; 4] = [
	Signal::SIGWINCH,
	Signal::SIGCHLD,
	Signal::SIGTERM,
	Signal::SIGHUP,
];
const WAIT_SLICE: Duration = Duration::from_millis(50);

pub(crate) fn answered_on_thread<T, A>(
	ask: A,
	interrupted: &dyn Fn() -> bool,
) -> Result<T, AskError>
where
	T: Send + 'static,
	A: FnOnce() -> io::Result<T> + Send + 'static,
{
	let (sender, receiver) = mpsc::channel();
	thread::Builder::new()
		.spawn(move || {
			let _unreceived = sender.send(handled_signal_blocked().and_then(|()| ask()));
		})
		.map_err(AskError::Io)
		.map_or_else(Err, |_detached| awaited(&receiver, interrupted))
}

fn handled_signal_blocked() -> io::Result<()> {
	HANDLED_SIGNAL_LIST
		.into_iter()
		.collect::<SigSet>()
		.thread_block()
		.map_err(io::Error::from)
}

fn awaited<T>(
	receiver: &Receiver<io::Result<T>>,
	interrupted: &dyn Fn() -> bool,
) -> Result<T, AskError> {
	loop {
		match receiver.recv_timeout(WAIT_SLICE) {
			Ok(answer) => return answer.map_err(AskError::from),
			Err(RecvTimeoutError::Disconnected) => {
				return Err(AskError::Io(io::Error::from(io::ErrorKind::BrokenPipe)));
			}
			Err(RecvTimeoutError::Timeout) if interrupted() => return Err(AskError::Interrupted),
			Err(RecvTimeoutError::Timeout) => {}
		}
	}
}
