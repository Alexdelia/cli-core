use std::io;
use std::os::fd::OwnedFd;
use std::process::{ExitStatus, Stdio};

use rustix::io::{Errno, Result as RustixResult};
use rustix::process::{Pid, Signal, kill_process};
use rustix::termios::tcsetwinsize;
use tokio::process::{Child, Command};
use tokio::task::yield_now;
use ui::TerminalSize;

use super::user_terminal::UserTerminal;
use crate::program::{Program, argument_list, executable};
use crate::real::pty_pair::{OutputProcessing, PtyPair};
use crate::real::winsize::winsize;

#[derive(Debug, PartialEq, Eq)]
pub struct TerminalRun {
	pub code: Option<i32>,
	pub cooked: bool,
	pub screen: Vec<u8>,
}

#[derive(Debug)]
pub struct LiveTerminal {
	process: Child,
	user: UserTerminal,
}

impl LiveTerminal {
	pub async fn finish(mut self) -> io::Result<TerminalRun> {
		let read = self.read_until(|_| false).await;
		let wait = self.process.wait().await;
		let cooked = self.is_cooked();
		read.and(wait)
			.and_then(|status| cooked.map(|is_cooked| (status, is_cooked)))
			.map(|(status, is_cooked)| TerminalRun {
				code: status.code(),
				cooked: is_cooked,
				screen: self.user.into_screen(),
			})
	}

	pub fn is_cooked(&self) -> io::Result<bool> {
		self.user.is_cooked()
	}

	fn pid(&self) -> RustixResult<Pid> {
		self.process
			.id()
			.and_then(|id| i32::try_from(id).ok())
			.and_then(Pid::from_raw)
			.ok_or(Errno::SRCH)
	}

	pub fn press(&self, key: &[u8]) -> io::Result<()> {
		self.user.press(key)
	}

	pub async fn read_until<F>(&mut self, shown: F) -> io::Result<()>
	where
		F: Fn(&[u8]) -> bool,
	{
		self.user.read_until(shown).await
	}

	pub fn resize(&self, size: TerminalSize) -> io::Result<()> {
		tcsetwinsize(self.user.master(), winsize(size))
			.and_then(|()| self.pid())
			.and_then(|pid| kill_process(pid, Signal::WINCH))
			.map_err(io::Error::from)
	}

	pub fn start(program: &Program, size: TerminalSize) -> io::Result<Self> {
		Self::start_with(program, size, |_| Ok(Stdio::null()))
	}

	pub fn start_answering(program: &Program, size: TerminalSize) -> io::Result<Self> {
		Self::start_with(program, size, |slave| slave.try_clone().map(Stdio::from))
	}

	fn start_with<F>(program: &Program, size: TerminalSize, answer: F) -> io::Result<Self>
	where
		F: FnOnce(&OwnedFd) -> io::Result<Stdio>,
	{
		PtyPair::open(Some(size), OutputProcessing::Off).map_or_else(Err, |pair| {
			let (master, slave) = pair.into_parts();
			answer(&slave)
				.and_then(|stdin| spawn_on(hermetic_command(program), stdin, slave))
				.map(|process| Self {
					process,
					user: UserTerminal::new(master),
				})
		})
	}

	fn still_running(&mut self) -> io::Result<()> {
		self.process.try_wait().and_then(ended_before_raw_mode)
	}

	pub fn terminate(&self) -> io::Result<()> {
		self.pid()
			.and_then(|pid| kill_process(pid, Signal::TERM))
			.map_err(io::Error::from)
	}

	pub async fn until_raw(&mut self) -> io::Result<()> {
		let mut cooked = Ok(true);
		while matches!(cooked, Ok(true)) {
			yield_now().await;
			cooked = self.still_running().and_then(|()| self.is_cooked());
		}
		cooked.map(drop)
	}
}

fn ended_before_raw_mode(exited: Option<ExitStatus>) -> io::Result<()> {
	exited.map_or(Ok(()), |status| {
		Err(io::Error::other(format!("ended before raw mode: {status}")))
	})
}

fn hermetic_command(program: &Program) -> Command {
	let mut command = Command::new(executable(program));
	let _: &mut Command = command
		.kill_on_drop(true)
		.args(argument_list(program))
		.current_dir(program.cwd())
		.env_clear()
		.envs(
			program
				.env_list()
				.iter()
				.map(|setting| (&setting.name, &setting.value)),
		);
	command
}

fn spawn_on(mut command: Command, stdin: Stdio, slave: OwnedFd) -> io::Result<Child> {
	slave.try_clone().map_or_else(Err, |stdout| {
		command.stdin(stdin).stdout(stdout).stderr(slave).spawn()
	})
}
