use std::ffi::OsString;
use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use clock::SystemClock;
use log_filter::LogFilter;
use proc::test_support::scripted_interrupt::ScriptedInterrupt;
use proc::{Interrupt, Launched, PreSessionBuffer, Program, Replay, SpawnError};
use tempfile::TempDir;
use tokio::runtime::Runtime;
use ui::run_dir::log_root;
use ui::test_support::run_input::START;
use ui::{EVENT_FILE_NAME, Stdio, THEME, UiEnv};

use super::demo_app::DEMO;
use super::fixed_run_setting::FixedRunSetting;
use super::paused_runtime::paused_runtime;
use crate::{Context, Environment, RunSetting};

pub const UID: u32 = 1000;
pub const BINARY: &str = "/app/demo";
pub const BINARY_FOUND: fn() -> io::Result<PathBuf> = || Ok(PathBuf::from(BINARY));
pub const NO_DETACH: &(dyn Fn(&Program) -> Result<Launched, SpawnError> + Sync) =
	&|_| Ok(Launched::running());
pub const NO_TERMINATE: &(dyn Fn(u32) -> io::Result<()> + Sync) = &|_| Ok(());
const PRIVATE_MODE: u32 = 0o700;

#[derive(Debug)]
pub struct Sandbox {
	pub dir: TempDir,
	pub env: Environment,
	pub pre_session: PreSessionBuffer,
	pub run_setting: FixedRunSetting,
	pub runner: Replay,
	pub runtime: fn() -> io::Result<Runtime>,
	pub signal_source: ScriptedInterrupt,
}

impl Sandbox {
	#[must_use]
	pub fn app_root(&self) -> PathBuf {
		self.dir.path().join(format!("{}-{UID}", self.env.app.name))
	}

	#[must_use]
	pub fn context<'sandbox>(&'sandbox self, stdio: &'sandbox mut Stdio) -> Context<'sandbox> {
		Context {
			binary: BINARY_FOUND,
			clock: || SystemClock::at(START),
			detach: NO_DETACH,
			env: &self.env,
			pre_session: &self.pre_session,
			run_setting: &self.run_setting,
			runner: &self.runner,
			runtime: self.runtime,
			signal_source: &self.signal_source,
			stdio,
			terminate: NO_TERMINATE,
			theme: &THEME,
		}
	}

	fn in_dir(dir: TempDir) -> Self {
		let env = Environment {
			app: DEMO,
			config_home: None,
			cwd: Ok(dir.path().to_path_buf()),
			home: None,
			log_filter: LogFilter::default(),
			path: OsString::new(),
			tmpdir: Some(dir.path().to_path_buf()),
			ui: UiEnv::default(),
			uid: UID,
		};
		Self {
			dir,
			env,
			pre_session: PreSessionBuffer::default(),
			run_setting: FixedRunSetting(RunSetting::DEFAULT),
			runner: Replay::empty(),
			runtime: paused_runtime,
			signal_source: ScriptedInterrupt::new(Vec::new()),
		}
	}

	#[must_use]
	pub fn interrupted(mut self, interrupt_list: Vec<(Duration, Interrupt)>) -> Self {
		self.signal_source = ScriptedInterrupt::new(interrupt_list);
		self
	}

	#[must_use]
	pub fn latest_run(&self) -> PathBuf {
		self.log_root().join("latest")
	}

	#[must_use]
	pub fn log_root(&self) -> PathBuf {
		log_root(self.env.app.name, Some(self.dir.path()), UID)
	}

	pub fn new() -> io::Result<Self> {
		TempDir::new().map(Self::in_dir)
	}

	pub fn recorded_run(&self, name: &str, event_text: &str) -> io::Result<PathBuf> {
		let run_dir = self.log_root().join(name);
		DirBuilder::new()
			.recursive(true)
			.mode(PRIVATE_MODE)
			.create(&run_dir)
			.and_then(|()| fs::write(run_dir.join(EVENT_FILE_NAME), event_text))
			.map(|()| run_dir)
	}

	#[must_use]
	pub fn with_run_setting(mut self, run_setting: RunSetting) -> Self {
		self.run_setting = FixedRunSetting(run_setting);
		self
	}

	#[must_use]
	pub fn with_tmpdir(mut self, tmpdir: &Path) -> Self {
		self.env.tmpdir = Some(tmpdir.to_path_buf());
		self
	}
}
