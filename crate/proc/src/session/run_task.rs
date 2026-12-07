use tokio::sync::oneshot;
use ui::resource::Command;
use ui::{Label, TaskStart, TerminalSize};

use super::drive::{Driven, drive};
use super::finished::Finished;
use super::held_terminal::HeldTerminal;
use super::hold::Hold;
use super::refusal::Refusal;
use super::run_hook::RunHook;
use super::session_handle::Session;
use super::task_outcome::refuse;
use super::terminal_lease::TerminalLease;
use crate::error::ProcError;
use crate::program::Program;
use crate::runner::{Child, LocalFuture};

struct Attached<'lease> {
	_handed: oneshot::Sender<()>,
	_hold: Hold<'lease>,
	_lease: Option<TerminalLease<'lease>>,
}

pub(super) fn run_task<'session>(
	session: &'session Session<'_>,
	label: Label,
	command: Option<Command>,
	requested: Program,
	hook: RunHook<'session>,
) -> LocalFuture<'session, Result<Finished, ProcError>> {
	Box::pin(async move {
		let wired = requested.on_terminal(session.on_terminal());
		let (attached, held_terminal) = acquire_terminal(session, &wired).await;
		let program = wired.interactive(held_terminal.is_some());
		let invocation = program.invocation();
		let argv = invocation.argv.clone();
		let start = TaskStart {
			label,
			command,
			invocation: Some(invocation),
		};
		let id = session
			.journal()
			.writable()
			.and_then(|()| session.token_tree().proceed())
			.and_then(|()| session.journal().start(session.clock().now(), start))?;
		let running = session.running().enter();
		let started = session.clock().elapsed();
		let mut size = session.size_watch();
		let spawn_size = *size.borrow_and_update();
		let finished = match spawn(session, &program, &argv, spawn_size) {
			Ok(child) => {
				child.pid().into_iter().for_each(hook.spawned);
				let task = Driven::new(hook, id, program, started);
				Ok(drive(session, task, child, size, held_terminal).await)
			}
			Err(refusal) => refuse(session, id, started, argv, refusal),
		};
		drop(running);
		drop(attached);
		finished
	})
}

fn acquire_terminal<'session>(
	session: &'session Session<'_>,
	program: &Program,
) -> LocalFuture<'session, (Option<Attached<'session>>, Option<HeldTerminal<'session>>)> {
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
