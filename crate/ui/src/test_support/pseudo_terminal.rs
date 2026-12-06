use std::os::fd::OwnedFd;

use rustix::fs::{Mode, OFlags, open};
use rustix::pty::{grantpt, ptsname, unlockpt};

const MULTIPLEXER: &str = "/dev/ptmx";

#[derive(Debug)]
pub(crate) struct PseudoTerminal {
	_master: OwnedFd,
	slave: OwnedFd,
}

impl PseudoTerminal {
	pub(crate) const fn slave(&self) -> &OwnedFd {
		&self.slave
	}
}

pub(crate) fn pseudo_terminal() -> PseudoTerminal {
	let flag_set = OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC;
	let master = open(MULTIPLEXER, flag_set, Mode::empty()).unwrap();
	grantpt(&master).unwrap();
	unlockpt(&master).unwrap();
	let name = ptsname(&master, Vec::new()).unwrap();
	let slave = open(name.as_c_str(), flag_set, Mode::empty()).unwrap();
	PseudoTerminal {
		_master: master,
		slave,
	}
}
