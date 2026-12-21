use std::io;

use rustix::io::Errno;
use rustix::process::{Pid, Signal, kill_process, kill_process_group};

pub fn terminate_pid(pid: u32) -> io::Result<()> {
	i32::try_from(pid)
		.ok()
		.and_then(Pid::from_raw)
		.ok_or(Errno::INVAL)
		.and_then(|target| kill_process(target, Signal::TERM))
		.map_err(io::Error::from)
}

pub fn terminate_group(group: u32) -> io::Result<()> {
	i32::try_from(group)
		.ok()
		.and_then(Pid::from_raw)
		.ok_or(Errno::INVAL)
		.and_then(|target| kill_process_group(target, Signal::TERM))
		.map_err(io::Error::from)
}

pub fn kill_group(group: u32) -> io::Result<()> {
	i32::try_from(group)
		.ok()
		.and_then(Pid::from_raw)
		.ok_or(Errno::INVAL)
		.and_then(|target| kill_process_group(target, Signal::KILL))
		.map_err(io::Error::from)
}
