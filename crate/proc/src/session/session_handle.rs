#[cfg(feature = "report")]
mod report_row_api;

use std::cell::Cell;
use std::path::{Path, PathBuf};

use clock::Clock;
use jiff::Timestamp;
use tokio::sync::watch;
use ui::resource::Command;
use ui::{AskError, Fragment, Label, Notice, Prose, RenderError, TaskId, TerminalSize};

use super::asked::asked;
use super::bounded_run::BoundedRun;
use super::finished::Finished;
use super::held_count::HeldCount;
use super::leader_follow::follow_leader;
use super::lease_cell::LeaseCell;
use super::output_silence::OutputSilence;
use super::run_bound::RunBound;
use super::run_hook::RunHook;
use super::run_task::run_task;
use super::running_count::RunningCount;
use super::task_handle::TaskHandle;
use super::terminal_access::TerminalAccess;
use super::terminal_input::TerminalInput;
use super::terminal_lease::TerminalLease;
use crate::cancel::TokenTree;
use crate::error::ProcError;
use crate::guard::{Guard, GuardList};
use crate::journal::Journal;
use crate::program::Program;
use crate::runner::{LocalFuture, Runner};

pub struct Session<'setup> {
	cancel: TokenTree,
	clock: &'setup dyn Clock,
	failure_forced: Cell<bool>,
	guard_list: GuardList,
	interrupt_accepted: Cell<bool>,
	journal: Journal,
	log_hold: HeldCount,
	on_terminal: bool,
	output_silence: OutputSilence,
	#[cfg(feature = "report")]
	report_mode: bool,
	runner: &'setup dyn Runner,
	running: RunningCount,
	size: watch::Receiver<Option<TerminalSize>>,
	terminal_input: Option<TerminalInput>,
	terminal_leased: LeaseCell,
}

impl<'setup> Session<'setup> {
	pub(super) fn accept_interrupt(&self) {
		self.interrupt_accepted.set(true);
	}

	pub fn cancel(&self) {
		self.cancel.run().cancel();
	}

	pub fn cancelled(&self) -> LocalFuture<'_, ()> {
		Box::pin(self.cancel.run().cancelled())
	}

	#[must_use]
	pub const fn clock(&self) -> &'setup dyn Clock {
		self.clock
	}

	pub fn confirm(&self, question: Vec<Fragment>) -> LocalFuture<'_, Result<bool, AskError>> {
		asked(self, move |at| self.journal.confirm(at, question))
	}

	pub fn error<N>(&self, task: Option<TaskId>, notice: N)
	where
		N: Into<Notice>,
	{
		self.journal.error(self.clock.now(), task, notice);
	}

	pub fn error_with_help(&self, task: Option<TaskId>, prose: Prose, help: Prose) {
		self.error(
			task,
			Notice {
				prose,
				help: Some(help),
			},
		);
	}

	pub(super) const fn failure_forced(&self) -> bool {
		self.failure_forced.get()
	}

	pub fn flushed(&self) -> LocalFuture<'_, ()> {
		Box::pin(self.journal.flushed())
	}

	pub fn followed<'session>(
		&'session self,
		run_dir: &'session Path,
		label_prefix: &'session str,
		started: Timestamp,
		released: &'session dyn Fn() -> bool,
	) -> LocalFuture<'session, Result<(), RenderError>> {
		follow_leader(self, run_dir, label_prefix, started, released)
	}

	pub fn force_failure(&self) {
		self.failure_forced.set(true);
	}

	pub fn guard(&self, guard: Box<dyn Guard>) {
		self.guard_list.push(guard);
	}

	pub(super) const fn guard_list(&self) -> &GuardList {
		&self.guard_list
	}

	pub fn info(&self, task: Option<TaskId>, fragment_list: Vec<Fragment>) {
		self.journal.info(self.clock.now(), task, fragment_list);
	}

	pub(super) const fn interrupt_accepted(&self) -> bool {
		self.interrupt_accepted.get()
	}

	pub(super) const fn journal(&self) -> &Journal {
		&self.journal
	}

	pub(super) const fn log_hold(&self) -> &HeldCount {
		&self.log_hold
	}

	pub fn log_path(&self, task: TaskId) -> LocalFuture<'_, Option<PathBuf>> {
		Box::pin(self.journal.log_path(task))
	}

	pub fn log_pointer(&self, task: Option<TaskId>, label: &Label) {
		self.journal
			.log_pointer(self.clock.now(), task, label.clone());
	}

	pub(super) fn new(
		journal: Journal,
		runner: &'setup dyn Runner,
		clock: &'setup dyn Clock,
		terminal: (bool, Option<TerminalInput>),
		size: watch::Receiver<Option<TerminalSize>>,
		cancel: TokenTree,
		#[cfg(feature = "report")] report_mode: bool,
	) -> Self {
		let (on_terminal, terminal_input) = terminal;
		Self {
			cancel,
			clock,
			failure_forced: Cell::default(),
			guard_list: GuardList::default(),
			interrupt_accepted: Cell::default(),
			journal,
			log_hold: HeldCount::default(),
			on_terminal,
			output_silence: OutputSilence::default(),
			#[cfg(feature = "report")]
			report_mode,
			runner,
			running: RunningCount::default(),
			size,
			terminal_input,
			terminal_leased: LeaseCell::default(),
		}
	}

	pub(super) const fn on_terminal(&self) -> bool {
		self.on_terminal
	}

	pub(super) const fn output_silence(&self) -> &OutputSilence {
		&self.output_silence
	}

	pub fn pick(
		&self,
		item_list: Vec<Fragment>,
	) -> LocalFuture<'_, Result<Option<usize>, AskError>> {
		asked(self, move |at| self.journal.pick(at, item_list))
	}

	pub fn proceed(&self) -> Result<(), ProcError> {
		self.cancel.proceed()
	}

	pub fn run(
		&self,
		label: Label,
		command: Option<Command>,
		program: Program,
	) -> LocalFuture<'_, Result<Finished, ProcError>> {
		self.run_hooked(label, command, program, RunHook::default())
	}

	pub fn run_bounded<'session>(
		&'session self,
		label: Label,
		command: Option<Command>,
		program: Program,
		bound: RunBound<'session>,
	) -> LocalFuture<'session, Result<BoundedRun, ProcError>> {
		run_task(self, label, command, program, bound)
	}

	#[must_use]
	pub fn run_dir(&self) -> &Path {
		self.journal.run_dir()
	}

	pub fn run_hooked<'session>(
		&'session self,
		label: Label,
		command: Option<Command>,
		program: Program,
		hook: RunHook<'session>,
	) -> LocalFuture<'session, Result<Finished, ProcError>> {
		let run = self.run_bounded(label, command, program, hook.into());
		Box::pin(async move { run.await.map(|bounded| bounded.finished) })
	}

	pub fn run_reporting<'session>(
		&'session self,
		label: Label,
		command: Option<Command>,
		program: Program,
		spawned: &'session dyn Fn(u32),
	) -> LocalFuture<'session, Result<Finished, ProcError>> {
		let hook = RunHook {
			spawned,
			..RunHook::default()
		};
		self.run_hooked(label, command, program, hook)
	}

	pub(super) const fn runner(&self) -> &'setup dyn Runner {
		self.runner
	}

	pub(super) const fn running(&self) -> &RunningCount {
		&self.running
	}

	pub(super) fn size_watch(&self) -> watch::Receiver<Option<TerminalSize>> {
		self.size.clone()
	}

	pub fn task(
		&self,
		label: Label,
		command: Option<Command>,
	) -> Result<TaskHandle<'_>, ProcError> {
		TaskHandle::start(self, label, command)
	}

	pub(super) fn terminal_lease(&self) -> LocalFuture<'_, TerminalAccess<'_>> {
		TerminalLease::wait(
			self.terminal_input.as_ref(),
			&self.terminal_leased,
			self.cancel.run(),
		)
	}

	pub(super) const fn token_tree(&self) -> &TokenTree {
		&self.cancel
	}

	pub fn warn<N>(&self, task: Option<TaskId>, notice: N)
	where
		N: Into<Notice>,
	{
		self.journal.warn(self.clock.now(), task, notice);
	}

	pub fn warn_with_help(&self, task: Option<TaskId>, prose: Prose, help: Prose) {
		self.warn(
			task,
			Notice {
				prose,
				help: Some(help),
			},
		);
	}
}
