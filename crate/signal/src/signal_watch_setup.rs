use std::fmt::{self, Debug, Formatter};
use std::io;

use app::{Context, Exit, fail, not_listening, not_started};
use clock::SystemClock;
use proc::SignalSource;
use tokio::runtime::Runtime;
use ui::{Mode, Prose, Stdio};

use crate::SignalWatch;

pub type SetupFailed<'failed> = &'failed dyn Fn(&mut Stdio, Prose, Exit) -> Exit;

pub struct SignalWatchSetup<'source> {
	pub clock: fn() -> SystemClock,
	pub runtime: fn() -> io::Result<Runtime>,
	pub signal_source: &'source dyn SignalSource,
}

impl<'source> SignalWatchSetup<'source> {
	pub fn context_listening<T, Body>(
		&self,
		context: &mut Context<'_>,
		failed: SetupFailed<'_>,
		body: Body,
	) -> Result<T, Exit>
	where
		Body: FnOnce(&mut Context<'_>, &SignalWatch<'_>) -> T,
	{
		let Context {
			binary,
			clock,
			detach,
			env,
			pre_session,
			run_setting,
			runner,
			runtime,
			signal_source,
			stdio,
			terminate,
			theme,
		} = context.reborrowed();
		self.reported_listening(stdio, failed, move |watched_stdio, watch| {
			let mut inner = Context {
				binary,
				clock,
				detach,
				env,
				pre_session,
				run_setting,
				runner,
				runtime,
				signal_source,
				stdio: watched_stdio,
				terminate,
				theme,
			};
			body(&mut inner, watch)
		})
	}

	pub fn listening<T, Body>(
		&self,
		stdio: &mut Stdio,
		error_mode: Mode,
		body: Body,
	) -> Result<T, Exit>
	where
		Body: FnOnce(&mut Stdio, &SignalWatch<'_>) -> T,
	{
		let failed = |failed_stdio: &mut Stdio, prose: Prose, exit| {
			fail(failed_stdio, error_mode, &prose, exit)
		};
		self.reported_listening(stdio, &failed, body)
	}

	#[must_use]
	pub fn of(context: &Context<'source>) -> Self {
		Self {
			clock: context.clock,
			runtime: context.runtime,
			signal_source: context.signal_source,
		}
	}

	fn reported_listening<T, Body>(
		&self,
		stdio: &mut Stdio,
		failed: SetupFailed<'_>,
		body: Body,
	) -> Result<T, Exit>
	where
		Body: FnOnce(&mut Stdio, &SignalWatch<'_>) -> T,
	{
		let runtime =
			(self.runtime)().map_err(|error| failed(stdio, not_started(&error), Exit::OsError))?;
		let _entered = runtime.enter();
		let clock = (self.clock)();
		let stream = self
			.signal_source
			.listen(&clock)
			.map_err(|error| failed(stdio, not_listening(&error), Exit::OsError))?;
		Ok(body(stdio, &SignalWatch::new(&runtime, &clock, stream)))
	}
}

impl Debug for SignalWatchSetup<'_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("SignalWatchSetup").finish_non_exhaustive()
	}
}
