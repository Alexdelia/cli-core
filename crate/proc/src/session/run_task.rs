use tokio::sync::oneshot;
use ui::resource::Command;
use ui::{Label, TaskId, TaskStart, TerminalSize};

use super::bounded_run::BoundedRun;
use super::drive::drive;
use super::held_terminal::HeldTerminal;
use super::hold::Hold;
use super::open_task::OpenTask;
use super::refusal::Refusal;
use super::run_bound::RunBound;
use super::run_hook::RunHook;
use super::session_handle::Session;
use super::stop_watch::StopWatch;
use super::task_outcome::{call_off, refuse};
use super::terminal_lease::TerminalLease;
use crate::error::ProcError;
use crate::program::Program;
use crate::runner::{Child, LocalFuture};

struct Attached<'lease> {
	_handed: oneshot::Sender<()>,
	_hold: Hold<'lease>,
	_lease: Option<TerminalLease<'lease>>,
}

type Acquired<'session> = (Option<Attached<'session>>, Option<HeldTerminal<'session>>);

pub(super) fn run_task<'session>(
	session: &'session Session<'_>,
	label: Label,
	command: Option<Command>,
	requested: Program,
	bound: RunBound<'session>,
) -> LocalFuture<'session, Result<BoundedRun, ProcError>> {
	Box::pin(async move {
		let wired = requested.on_terminal(session.on_terminal());
		let mut stop_watch = StopWatch::new(bound.limit, bound.stopped);
		let acquired = tokio::select! {
			biased;
			() = stop_watch.asked() => None,
			acquired = acquire_terminal(session, &wired) => Some(acquired),
		};
		let Some((attached, held_terminal)) = acquired else {
			return start(session, label, command, &wired).map(|id| call_off(session, id));
		};
		let program = wired.interactive(held_terminal.is_some());
		let id = start(session, label, command, &program)?;
		let running = session.running().enter();
		let run = run_started(session, id, program, bound.hook, stop_watch, held_terminal).await;
		drop(running);
		drop(attached);
		run
	})
}

fn run_started<'session>(
	session: &'session Session<'_>,
	id: TaskId,
	program: Program,
	hook: RunHook<'session>,
	mut stop_watch: StopWatch<'session>,
	held_terminal: Option<HeldTerminal<'session>>,
) -> LocalFuture<'session, Result<BoundedRun, ProcError>> {
	Box::pin(async move {
		let argv = program.invocation().argv;
		let started = session.clock().elapsed();
		let mut size = session.size_watch();
		let spawn_size = *size.borrow_and_update();
		match spawn(session, &program, &argv, spawn_size) {
			Ok(child) => {
				let mut task = OpenTask::new(session, child, id, started);
				task.child().pid().into_iter().for_each(hook.spawned);
				if task.child().is_group_only() {
					session.warn_group_only();
				}
				stop_watch.spawned(session.clock(), started);
				Ok(drive(
					session,
					task,
					program,
					hook,
					stop_watch,
					size,
					held_terminal,
				)
				.await)
			}
			Err(refusal) => {
				refuse(session, id, started, argv, refusal).map(|finished| BoundedRun {
					finished,
					stop: None,
				})
			}
		}
	})
}

fn start(
	session: &Session<'_>,
	label: Label,
	command: Option<Command>,
	program: &Program,
) -> Result<TaskId, ProcError> {
	let start = TaskStart {
		label,
		command,
		invocation: Some(program.invocation()),
	};
	session
		.journal()
		.writable()
		.and_then(|()| session.token_tree().proceed())?;
	session.journal().start(session.clock().now(), start)
}

fn acquire_terminal<'session>(
	session: &'session Session<'_>,
	program: &Program,
) -> LocalFuture<'session, Acquired<'session>> {
	let hands_over = program.is_attached();
	let needs_lease = program.can_pass_through() || hands_over;
	Box::pin(async move {
		let mut terminal_lease = if needs_lease {
			session.terminal_lease().await.lease()
		} else {
			None
		};
		let attached = if hands_over {
			Some(Attached {
				_hold: session.log_hold().hold(),
				_handed: session.journal().hand_over(session.clock().now()).await,
				_lease: terminal_lease.take(),
			})
		} else {
			None
		};
		let held_terminal = match terminal_lease {
			Some(lease) => HeldTerminal::hold(session.journal(), session.clock(), lease).await,
			None => None,
		};
		(attached, held_terminal)
	})
}

fn spawn<'session>(
	session: &'session Session<'_>,
	program: &Program,
	argv: &[String],
	size: Option<TerminalSize>,
) -> Result<Box<dyn Child + 'session>, Refusal> {
	session
		.runner()
		.check_directory(program.cwd())
		.map_err(|error| Refusal::cwd(program, &error))?;
	session
		.runner()
		.spawn(program, size, session.clock())
		.map_err(|error| Refusal::spawn(argv, &error))
}
