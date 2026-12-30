use std::collections::VecDeque;
use std::future;
use std::io;
use std::os::fd::{BorrowedFd, OwnedFd};
use std::process::ExitStatus;

use rustix::io::Errno;
use rustix::process::{Pid, test_kill_process_group};
use tokio::process::{Child as Process, ChildStderr, ChildStdout};
use ui::{ChildExit, Stream, TerminalSize};

use super::exit_status::child_exit;
use super::group_signal::{SignalTarget, signal_group};
use super::leader_child::first_child;
use super::output_decoder::OutputRead;
use super::output_reader::OutputReader;
use super::output_source::OutputSource;
use super::process_pid::process_pid;
use super::pty_resize::resize_pty;
use super::session_sweep::SessionSweep;
use super::signal_delivery::{deliver, raw_signal};
use super::spawn::Spawned;
use crate::runner::{Child, ChildEvent, LocalFuture, Signal};

enum ExitState {
	Known { exit: Option<ChildExit>, held: bool },
	Reported,
	Running,
}

pub(super) struct ProcessChild<O, E> {
	exit: ExitState,
	group: Option<Pid>,
	pending: VecDeque<ChildEvent>,
	process: Process,
	stderr: Option<OutputReader<E>>,
	stdout: Option<OutputReader<O>>,
	sweep: Option<SessionSweep>,
}

impl ProcessChild<ChildStdout, ChildStderr> {
	pub(super) fn boxed<'child>(mut spawned: Spawned, quiet: bool) -> Box<dyn Child + 'child> {
		let stdout = spawned
			.process
			.stdout
			.take()
			.map(|pipe| pipe_reader(pipe, Stream::Stdout, quiet));
		let stderr = spawned
			.process
			.stderr
			.take()
			.map(|pipe| pipe_reader(pipe, Stream::Stderr, quiet));
		Self::boxed_with(spawned, stdout, stderr)
	}
}

impl<O, E> ProcessChild<O, E>
where
	O: OutputSource,
	E: OutputSource,
{
	pub(super) fn boxed_with<'child>(
		spawned: Spawned,
		stdout: Option<OutputReader<O>>,
		stderr: Option<OutputReader<E>>,
	) -> Box<dyn Child + 'child>
	where
		O: 'child,
		E: 'child,
	{
		let Spawned {
			in_session,
			process,
		} = spawned;
		Box::new(Self {
			exit: ExitState::Running,
			group: process_pid(&process),
			pending: VecDeque::new(),
			sweep: process.id().filter(|_| in_session).map(SessionSweep::new),
			process,
			stderr,
			stdout,
		})
	}

	const fn due_exit(&mut self) -> Option<ChildEvent> {
		match self.exit {
			ExitState::Known { exit, held } if held || !self.output_open() => {
				self.exit = ExitState::Reported;
				Some(ChildEvent::Exited(exit))
			}
			ExitState::Known {
				exit: _exit,
				held: _held,
			} => None,
			ExitState::Reported | ExitState::Running => None,
		}
	}

	fn leader(&self) -> Option<Pid> {
		process_pid(&self.process)
	}

	async fn next_event(&mut self) -> Option<ChildEvent> {
		loop {
			if let Some(event) = self.pending.pop_front().or_else(|| self.due_exit()) {
				return Some(event);
			}
			if matches!(self.exit, ExitState::Reported) && !self.output_open() {
				return None;
			}
			self.step().await;
		}
	}

	fn output_hung_up(&self) -> bool {
		self.stdout.as_ref().is_none_or(OutputReader::hung_up)
			&& self.stderr.as_ref().is_none_or(OutputReader::hung_up)
	}

	const fn output_open(&self) -> bool {
		self.stdout.is_some() || self.stderr.is_some()
	}

	fn reap(&mut self, wait: io::Result<ExitStatus>) {
		self.exit = ExitState::Known {
			exit: child_exit(wait),
			held: !self.output_hung_up(),
		};
	}

	const fn reaped(&self) -> bool {
		!matches!(self.exit, ExitState::Running)
	}

	async fn step(&mut self) {
		tokio::select! {
			read = read_open(&mut self.stdout) => absorb(&mut self.pending, &mut self.stdout, read),
			read = read_open(&mut self.stderr) => absorb(&mut self.pending, &mut self.stderr, read),
			wait = self.process.wait(), if matches!(self.exit, ExitState::Running) => self.reap(wait),
		}
	}
}

impl<O, E> Child for ProcessChild<O, E>
where
	O: OutputSource,
	E: OutputSource,
{
	fn group_alive(&self) -> bool {
		self.group
			.is_some_and(|group| test_kill_process_group(group).is_ok())
	}

	fn has_exited(&mut self) -> bool {
		if !self.reaped()
			&& let Ok(Some(status)) = self.process.try_wait()
		{
			self.reap(Ok(status));
		}
		self.reaped()
	}

	fn is_group_only(&self) -> bool {
		self.sweep.is_none()
	}

	fn kill_session(&mut self) {
		let reaped = self.reaped();
		if let Some(sweep) = self.sweep.as_mut() {
			sweep.kill(reaped);
		}
	}

	fn next(&mut self) -> LocalFuture<'_, Option<ChildEvent>> {
		Box::pin(self.next_event())
	}

	fn note_session(&mut self, before: Signal) {
		if before == Signal::Kill {
			return self.kill_session();
		}
		let reaped = self.reaped();
		if let Some(sweep) = self.sweep.as_mut() {
			sweep.note(reaped);
		}
	}

	fn pid(&self) -> Option<u32> {
		self.process.id()
	}

	fn resize(&mut self, size: TerminalSize) -> io::Result<()> {
		let stdout = self.stdout.as_ref().and_then(OutputReader::terminal);
		let stderr = self.stderr.as_ref().and_then(OutputReader::terminal);
		stdout.or(stderr).map_or(Ok(()), |master| {
			resize_pty(master, self.group, self.reaped(), size)
		})
	}

	fn signal(&mut self, signal: Signal) -> io::Result<()> {
		self.group
			.ok_or(Errno::SRCH)
			.and_then(|group| {
				signal_group(group, raw_signal(signal), self.reaped())
					.map(|target| sent(signal, group, target))
			})
			.map_err(io::Error::from)
	}

	fn signal_leader(&mut self, signal: Signal) -> io::Result<()> {
		signal_one(self.leader(), signal, sent_to_leader)
	}

	fn signal_leader_child(&mut self, signal: Signal) -> io::Result<()> {
		let leader = self.leader();
		leader.and_then(first_child).map_or_else(
			|| signal_one(leader, signal, sent_to_leader),
			|child| signal_one(Some(child), signal, sent_to_leader_child),
		)
	}

	fn take_input(&mut self) -> Option<OwnedFd> {
		self.stdout
			.as_ref()
			.and_then(OutputReader::terminal)
			.and_then(clone_input)
	}
}

fn clone_input(master: BorrowedFd<'_>) -> Option<OwnedFd> {
	master.try_clone_to_owned().ok()
}

pub(super) fn absorb<R>(
	pending: &mut VecDeque<ChildEvent>,
	slot: &mut Option<OutputReader<R>>,
	read: OutputRead,
) {
	let (event_list, closed) = read.into_parts();
	pending.extend(event_list);
	if closed {
		*slot = None;
	}
}

fn pipe_reader<R>(pipe: R, stream: Stream, quiet: bool) -> OutputReader<R>
where
	R: OutputSource,
{
	if quiet {
		OutputReader::quiet(pipe, stream)
	} else {
		OutputReader::new(pipe, stream)
	}
}

async fn read_open<R>(slot: &mut Option<OutputReader<R>>) -> OutputRead
where
	R: OutputSource,
{
	match slot.as_mut() {
		Some(reader) => reader.read().await,
		None => future::pending().await,
	}
}

fn sent(signal: Signal, group: Pid, target: SignalTarget) {
	match target {
		SignalTarget::Group => tracing::debug!(?signal, pgid = group.as_raw_pid(), "signal sent"),
		SignalTarget::Launcher => tracing::debug!(
			?signal,
			pid = group.as_raw_pid(),
			"signal sent to the launcher before its session"
		),
	}
}

fn sent_to_leader(signal: Signal, leader: Pid) {
	tracing::debug!(
		?signal,
		pid = leader.as_raw_pid(),
		"signal sent to the leader"
	);
}

fn sent_to_leader_child(signal: Signal, child: Pid) {
	tracing::debug!(
		?signal,
		pid = child.as_raw_pid(),
		"signal sent to the leader's child"
	);
}

fn signal_one(target: Option<Pid>, signal: Signal, sent: fn(Signal, Pid)) -> io::Result<()> {
	target
		.ok_or(Errno::SRCH)
		.and_then(|pid| deliver(pid, signal).map(|()| sent(signal, pid)))
		.map_err(io::Error::from)
}
