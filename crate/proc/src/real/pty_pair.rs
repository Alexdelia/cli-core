use std::io;
use std::os::fd::OwnedFd;

use rustix::fs::{Mode, OFlags, fcntl_getfl, fcntl_setfl, open};
use rustix::io::Result as RustixResult;
use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{OptionalActions, OutputModes, tcgetattr, tcsetattr, tcsetwinsize};
use ui::TerminalSize;

use super::pty_master::PtyMaster;
use super::winsize::winsize;

const DEFAULT_SIZE: TerminalSize = TerminalSize { rows: 24, cols: 80 };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OutputProcessing {
	Off,
	On,
}

impl OutputProcessing {
	const fn removed(self) -> OutputModes {
		match self {
			Self::Off => OutputModes::OPOST,
			Self::On => OutputModes::empty(),
		}
	}
}

pub(crate) struct PtyPair {
	master: PtyMaster,
	slave: OwnedFd,
}

impl PtyPair {
	fn from_terminal((master, slave): (OwnedFd, OwnedFd)) -> io::Result<Self> {
		PtyMaster::new(master).map(|pty_master| Self {
			master: pty_master,
			slave,
		})
	}

	pub(crate) fn into_parts(self) -> (PtyMaster, OwnedFd) {
		(self.master, self.slave)
	}

	#[cfg(test)]
	pub(crate) const fn master(&self) -> &PtyMaster {
		&self.master
	}

	pub(crate) fn open(
		size: Option<TerminalSize>,
		processing: OutputProcessing,
	) -> io::Result<Self> {
		open_terminal(size, processing).and_then(Self::from_terminal)
	}

	#[cfg(test)]
	pub(crate) const fn slave(&self) -> &OwnedFd {
		&self.slave
	}
}

pub(crate) fn open_terminal(
	size: Option<TerminalSize>,
	processing: OutputProcessing,
) -> io::Result<(OwnedFd, OwnedFd)> {
	openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC)
		.and_then(|master| open_slave(&master).map(|slave| (master, slave)))
		.and_then(|(master, slave)| {
			configure(&master, &slave, size, processing).map(|()| (master, slave))
		})
		.map_err(io::Error::from)
}

pub(super) fn open_slave(master: &OwnedFd) -> RustixResult<OwnedFd> {
	let name = grantpt(master)
		.and_then(|()| unlockpt(master))
		.and_then(|()| ptsname(master, Vec::new()))?;
	open(
		name.as_c_str(),
		OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC,
		Mode::empty(),
	)
}

pub(super) fn configure(
	master: &OwnedFd,
	slave: &OwnedFd,
	size: Option<TerminalSize>,
	processing: OutputProcessing,
) -> RustixResult<()> {
	let flag_set = tcgetattr(slave)
		.and_then(|mut termios| {
			termios.output_modes.remove(processing.removed());
			tcsetattr(slave, OptionalActions::Now, &termios)
		})
		.and_then(|()| tcsetwinsize(master, winsize(size.unwrap_or(DEFAULT_SIZE))))
		.and_then(|()| fcntl_getfl(master))?;
	fcntl_setfl(master, flag_set | OFlags::NONBLOCK)
}
