use std::fmt::{self, Debug, Formatter};
use std::io;
use std::path::PathBuf;

use clock::SystemClock;
use proc::{Launched, PreSessionBuffer, Program, Runner, SignalSource, SpawnError};
use tokio::runtime::Runtime;
use ui::{Stdio, Theme};

use crate::{Environment, RunSettingSource};

pub struct Context<'context> {
	pub binary: fn() -> io::Result<PathBuf>,
	pub clock: fn() -> SystemClock,
	pub detach: &'context dyn Fn(&Program) -> Result<Launched, SpawnError>,
	pub env: &'context Environment,
	pub pre_session: &'context PreSessionBuffer,
	pub run_setting: &'context dyn RunSettingSource,
	pub runner: &'context dyn Runner,
	pub runtime: fn() -> io::Result<Runtime>,
	pub signal_source: &'context dyn SignalSource,
	pub stdio: &'context mut Stdio,
	pub terminate: &'context (dyn Fn(u32) -> io::Result<()> + Sync),
	pub theme: &'static Theme,
}

impl Context<'_> {
	pub fn reborrowed(&mut self) -> Context<'_> {
		Context {
			binary: self.binary,
			clock: self.clock,
			detach: self.detach,
			env: self.env,
			pre_session: self.pre_session,
			run_setting: self.run_setting,
			runner: self.runner,
			runtime: self.runtime,
			signal_source: self.signal_source,
			stdio: &mut *self.stdio,
			terminate: self.terminate,
			theme: self.theme,
		}
	}
}

impl Debug for Context<'_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("Context")
			.field("env", &self.env)
			.finish_non_exhaustive()
	}
}
