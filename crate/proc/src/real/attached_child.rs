use std::io;

use rustix::io::Errno;
use rustix::process::Pid;
use tokio::process::Child as Process;
use ui::TerminalSize;

use super::exit_status::child_exit;
use super::process_pid::process_pid;
use super::signal_delivery::deliver;
use crate::runner::{Child, ChildEvent, LocalFuture, Signal};

pub(super) struct AttachedChild {
	exit_reported: bool,
	process: Process,
}

impl AttachedChild {
	pub(super) fn boxed<'child>(process: Process) -> Box<dyn Child + 'child> {
		Box::new(Self {
			exit_reported: false,
			process,
		})
	}

	async fn next_event(&mut self) -> Option<ChildEvent> {
		if self.exit_reported {
			return None;
		}
		let wait = self.process.wait().await;
		self.exit_reported = true;
		Some(ChildEvent::Exited(child_exit(wait)))
	}

	fn unreaped_pid(&self) -> Option<Pid> {
		process_pid(&self.process)
	}
}

impl Child for AttachedChild {
	fn group_alive(&self) -> bool {
		self.unreaped_pid().is_some()
	}

	fn has_exited(&mut self) -> bool {
		matches!(self.process.try_wait(), Ok(Some(_)))
	}

	fn next(&mut self) -> LocalFuture<'_, Option<ChildEvent>> {
		Box::pin(self.next_event())
	}

	fn pid(&self) -> Option<u32> {
		self.process.id()
	}

	fn resize(&mut self, _size: TerminalSize) -> io::Result<()> {
		Ok(())
	}

	fn signal(&mut self, signal: Signal) -> io::Result<()> {
		self.unreaped_pid()
			.ok_or(Errno::SRCH)
			.and_then(|pid| deliver(pid, signal))
			.map_err(io::Error::from)
	}
}
