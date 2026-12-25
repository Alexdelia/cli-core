use std::thread;
#[cfg(feature = "report")]
use std::thread::Scope;
use std::time::Duration;

#[cfg(feature = "report")]
use clock::Clock;
use tokio::runtime::Runtime;
use tokio::sync::watch;
#[cfg(feature = "report")]
use tokio_util::sync::DropGuard;
#[cfg(feature = "report")]
use ui::ReportConfig;
use ui::{EventLog, TerminalSize};

use super::heartbeat::tick_while_running;
#[cfg(feature = "report")]
use super::live_settle::settle_beside_body;
use super::log_drain::drain_log;
use super::output_silence::tick_after_output;
use super::release_phase::release_phase;
use super::session_end::SessionEnd;
use super::session_error::SessionError;
use super::session_handle::Session;
use super::setup::SessionSetup;
use super::window_change::{redraw_on_window_change, window_change};
use crate::cancel::{TokenTree, alongside, watch};
use crate::diagnostic::journal_dispatch;
#[cfg(feature = "report")]
use crate::journal::Journal;
use crate::journal::{LogThread, QUEUE_BYTE_LIMIT, log_thread};
use crate::signal_source::InterruptStream;

#[derive(Clone, Copy)]
struct RunLimit {
	limit: usize,
	#[cfg(feature = "report")]
	report_mode: bool,
}

impl RunLimit {
	const fn new(limit: usize) -> Self {
		Self {
			limit,
			#[cfg(feature = "report")]
			report_mode: false,
		}
	}

	#[cfg(feature = "report")]
	const fn report(limit: usize) -> Self {
		Self {
			limit,
			report_mode: true,
		}
	}

	#[cfg(feature = "report")]
	fn settling<'scope, 'env>(
		self,
		scope: &'scope Scope<'scope, 'env>,
		clock: &'env dyn Clock,
		journal: &Journal,
	) -> Option<DropGuard> {
		self.report_mode
			.then(|| settle_beside_body(scope, clock, journal))
	}
}

pub fn session<T, B>(setup: SessionSetup<'_>, body: B) -> Result<SessionEnd<T>, SessionError>
where
	B: AsyncFnOnce(&Session<'_>) -> T,
{
	bounded_session_mode(setup, RunLimit::new(QUEUE_BYTE_LIMIT), body)
}

#[cfg(feature = "report")]
pub fn session_report<T, B>(
	setup: SessionSetup<'_>,
	_config: ReportConfig,
	body: B,
) -> Result<SessionEnd<T>, SessionError>
where
	B: AsyncFnOnce(&Session<'_>) -> T,
{
	bounded_session_mode(setup, RunLimit::report(QUEUE_BYTE_LIMIT), body)
}

#[cfg(test)]
pub(crate) fn bounded_session<T, B>(
	setup: SessionSetup<'_>,
	limit: usize,
	body: B,
) -> Result<SessionEnd<T>, SessionError>
where
	B: AsyncFnOnce(&Session<'_>) -> T,
{
	bounded_session_mode(setup, RunLimit::new(limit), body)
}

fn bounded_session_mode<T, B>(
	setup: SessionSetup<'_>,
	run_limit: RunLimit,
	body: B,
) -> Result<SessionEnd<T>, SessionError>
where
	B: AsyncFnOnce(&Session<'_>) -> T,
{
	let SessionSetup {
		mut log,
		runtime,
		runner,
		clock,
		signal_source,
		on_terminal,
		size: initial_size,
		terminal_input,
		log_filter,
		pre_session,
	} = setup;
	let start = clock.elapsed();
	let _entered = runtime.enter();
	let mut stream = signal_source.listen(clock).map_err(SessionError::Listen)?;
	let window_change = window_change(&log, signal_source, clock);
	let size = watch_size(&mut log, initial_size);
	thread::scope(|scope| {
		let cancel = TokenTree::new();
		let (journal, log_thread) = log_thread(scope, log, cancel.run().clone(), run_limit.limit);
		let session = Session::new(
			journal,
			runner,
			clock,
			(on_terminal, terminal_input),
			size,
			cancel,
			#[cfg(feature = "report")]
			run_limit.report_mode,
		);
		let body_then_release = async {
			#[cfg(feature = "report")]
			let _settling = run_limit.settling(scope, clock, session.journal());
			let value = body(&session).await;
			release_phase(&session).await;
			value
		};
		let dispatch = journal_dispatch(session.journal().clone(), clock.detached(), log_filter);
		pre_session.flush(session.journal(), clock.now());
		let redraw = redraw_on_window_change(window_change, session.journal(), clock);
		let ticking = alongside(tick_while_running(&session), tick_after_output(&session));
		let value = runtime.block_on(alongside(
			alongside(alongside(body_then_release, redraw), ticking),
			watch(&mut *stream, session.token_tree()),
		));
		pre_session.flush(session.journal(), clock.now());
		drop(dispatch);
		closed(runtime, log_thread, &session, &mut *stream, start, value)
	})
}

fn closed<T>(
	runtime: &Runtime,
	log_thread: LogThread,
	session: &Session<'_>,
	stream: &mut dyn InterruptStream,
	start: Duration,
	value: T,
) -> Result<SessionEnd<T>, SessionError> {
	let clock = session.clock();
	let closing = log_thread.close(
		clock.now(),
		clock
			.elapsed()
			.saturating_sub(start)
			.saturating_add(session.earlier()),
		failed(session),
		session.token_tree().kill().is_cancelled(),
	);
	runtime
		.block_on(drain_log(closing, stream, session.token_tree()))
		.map(|outcome| SessionEnd {
			value,
			outcome,
			interrupt: session.token_tree().first(),
		})
		.map_err(SessionError::Log)
}

fn watch_size(
	log: &mut EventLog<'_>,
	initial_size: Option<TerminalSize>,
) -> watch::Receiver<Option<TerminalSize>> {
	let (resize_sender, size) = watch::channel(log.size().or(initial_size));
	log.on_resize(Box::new(move |resized| {
		let _: Option<TerminalSize> = resize_sender.send_replace(Some(resized));
	}));
	size
}

fn failed(session: &Session<'_>) -> bool {
	session.failure_forced()
		|| (session.token_tree().first().is_some() && !session.interrupt_accepted())
}
