use std::ffi::OsString;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

use ui::Invocation;
use ui::resource::Command;

use super::EnvSetting;
use super::child_env::ChildEnv;
use super::interrupt_scope::InterruptScope;
use super::stdin_content::StdinContent;
use super::stream_plan::StreamPlan;
use super::wiring::Wiring;
use super::{recorded_invocation, task_command};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
	accepted_exit_list: Vec<RangeInclusive<i32>>,
	argv: Vec<OsString>,
	child_env: ChildEnv,
	cwd: PathBuf,
	interrupt_scope: InterruptScope,
	launch_word_list: Vec<OsString>,
	stdin: Option<StdinContent>,
	stream_plan: StreamPlan,
}

impl Program {
	#[must_use]
	pub fn accept_exit(self, code: i32) -> Self {
		self.accept_exit_range(code..=code)
	}

	#[must_use]
	pub fn accept_exit_range(mut self, range: RangeInclusive<i32>) -> Self {
		self.accepted_exit_list.push(range);
		self
	}

	#[must_use]
	pub fn accepted_exit_list(&self) -> &[RangeInclusive<i32>] {
		&self.accepted_exit_list
	}

	#[must_use]
	pub fn arg<A>(mut self, argument: A) -> Self
	where
		A: Into<OsString>,
	{
		self.argv.push(argument.into());
		self
	}

	#[must_use]
	pub fn arg_list<L, A>(mut self, argument_list: L) -> Self
	where
		L: IntoIterator<Item = A>,
		A: Into<OsString>,
	{
		self.argv.extend(argument_list.into_iter().map(Into::into));
		self
	}

	#[must_use]
	pub fn argv(&self) -> &[OsString] {
		&self.argv
	}

	#[must_use]
	pub const fn attached(mut self) -> Self {
		self.stream_plan = self.stream_plan.attached();
		self
	}

	pub(crate) const fn can_pass_through(&self) -> bool {
		self.stream_plan.can_pass_through()
	}

	#[must_use]
	pub const fn capture_quiet(mut self, limit: u64) -> Self {
		self.stream_plan = self.stream_plan.capture_quiet(limit);
		self
	}

	#[must_use]
	pub const fn capture_stderr_apart(mut self) -> Self {
		self.stream_plan = self.stream_plan.capture_stderr_apart();
		self
	}

	#[must_use]
	pub const fn capture_stdout(mut self) -> Self {
		self.stream_plan = self.stream_plan.capture_stdout();
		self
	}

	#[must_use]
	pub const fn capture_stdout_hidden(mut self) -> Self {
		self.stream_plan = self.stream_plan.capture_stdout_hidden();
		self
	}

	#[must_use]
	pub const fn captures_quietly(&self) -> bool {
		self.quiet_limit().is_some()
	}

	#[must_use]
	pub const fn captures_stderr_apart(&self) -> bool {
		self.stream_plan.captures_stderr_apart()
	}

	#[must_use]
	pub const fn captures_stdout(&self) -> bool {
		self.stream_plan.captures_stdout()
	}

	pub(crate) const fn child_env(&self) -> &ChildEnv {
		&self.child_env
	}

	#[must_use]
	pub const fn clears_env(&self) -> bool {
		self.child_env.is_cleared()
	}

	#[must_use]
	pub fn command(&self) -> Command {
		task_command::command(self)
	}

	#[must_use]
	pub fn cwd(&self) -> &Path {
		&self.cwd
	}

	#[must_use]
	pub fn env<N, V>(mut self, name: N, value: V) -> Self
	where
		N: Into<OsString>,
		V: Into<OsString>,
	{
		self.child_env.set(name.into(), value.into(), false);
		self
	}

	#[must_use]
	pub const fn env_clear(mut self) -> Self {
		self.child_env.clear();
		self
	}

	#[must_use]
	pub fn env_list(&self) -> &[EnvSetting] {
		self.child_env.setting_list()
	}

	#[must_use]
	pub fn env_remove<N>(mut self, name: N) -> Self
	where
		N: Into<OsString>,
	{
		self.child_env.remove(name.into());
		self
	}

	#[must_use]
	pub const fn hides_stdout(&self) -> bool {
		self.stream_plan.hides_stdout()
	}

	pub(crate) const fn interactive(mut self, interactive: bool) -> Self {
		self.stream_plan = self.stream_plan.interactive(interactive);
		self
	}

	#[must_use]
	pub const fn interrupt_leader(mut self) -> Self {
		self.interrupt_scope = InterruptScope::Leader;
		self
	}

	#[must_use]
	pub const fn interrupt_leader_child(mut self) -> Self {
		self.interrupt_scope = InterruptScope::LeaderChild;
		self
	}

	pub(crate) const fn interrupt_scope(&self) -> InterruptScope {
		self.interrupt_scope
	}

	#[must_use]
	pub const fn interrupts_leader(&self) -> bool {
		matches!(self.interrupt_scope, InterruptScope::Leader)
	}

	#[must_use]
	pub const fn interrupts_leader_child(&self) -> bool {
		matches!(self.interrupt_scope, InterruptScope::LeaderChild)
	}

	#[must_use]
	pub fn invocation(&self) -> Invocation {
		recorded_invocation::invocation(self)
	}

	#[must_use]
	pub const fn is_attached(&self) -> bool {
		self.stream_plan.is_attached()
	}

	#[must_use]
	pub fn launch_word_list(&self) -> &[OsString] {
		&self.launch_word_list
	}

	#[must_use]
	pub fn new<P, C>(program: P, cwd: C) -> Self
	where
		P: Into<OsString>,
		C: Into<PathBuf>,
	{
		Self {
			accepted_exit_list: Vec::new(),
			argv: vec![program.into()],
			child_env: ChildEnv::inherited(),
			cwd: cwd.into(),
			interrupt_scope: InterruptScope::Group,
			launch_word_list: Vec::new(),
			stdin: None,
			stream_plan: StreamPlan::new(),
		}
	}

	pub(crate) const fn on_terminal(mut self, on_terminal: bool) -> Self {
		self.stream_plan = self.stream_plan.on_terminal(on_terminal);
		self
	}

	#[must_use]
	pub const fn passthrough(mut self) -> Self {
		if self.stdin.is_none() {
			self.stream_plan = self.stream_plan.passthrough();
		}
		self
	}

	#[must_use]
	pub fn prefixed<L, A>(mut self, prefix_list: L) -> Self
	where
		L: IntoIterator<Item = A>,
		A: Into<OsString>,
	{
		let mut argv: Vec<OsString> = prefix_list.into_iter().map(Into::into).collect();
		argv.append(&mut self.argv);
		self.argv = argv;
		self
	}

	pub(crate) const fn quiet_limit(&self) -> Option<u64> {
		self.stream_plan.quiet_limit()
	}

	#[must_use]
	pub fn secret_env<N, V>(mut self, name: N, value: V) -> Self
	where
		N: Into<OsString>,
		V: Into<OsString>,
	{
		self.child_env.set(name.into(), value.into(), true);
		self
	}

	#[must_use]
	pub fn stdin_byte_list(&self) -> Option<&[u8]> {
		self.stdin.as_ref().map(StdinContent::byte_list)
	}

	#[must_use]
	pub fn stdin_bytes<B>(mut self, byte_list: B) -> Self
	where
		B: Into<Vec<u8>>,
	{
		self.stdin = Some(StdinContent::new(byte_list.into()));
		self.stream_plan = self.stream_plan.without_passthrough();
		self
	}

	#[must_use]
	pub fn tell_launcher(mut self, word_list: Vec<OsString>) -> Self {
		self.launch_word_list = word_list;
		self
	}

	pub(crate) const fn wiring(&self) -> Wiring {
		self.stream_plan.wiring()
	}
}
