use super::interaction::Interaction;
use super::screen::Screen;
use super::stderr_capture::StderrCapture;
use super::wiring::Wiring;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct StreamPlan {
	capture_stdout: bool,
	hide_stdout: bool,
	interaction: Interaction,
	quiet_limit: Option<u64>,
	screen: Screen,
	stderr_capture: StderrCapture,
}

impl StreamPlan {
	pub(super) const fn attached(mut self) -> Self {
		if self.quiet_limit.is_none() {
			self.interaction = Interaction::Attached;
		}
		self
	}

	pub(super) const fn can_pass_through(self) -> bool {
		matches!(self.interaction, Interaction::Passthrough)
			&& matches!(self.screen, Screen::Terminal)
	}

	pub(super) const fn capture_quiet(mut self, limit: u64) -> Self {
		self.interaction = Interaction::Recorded;
		self.quiet_limit = Some(limit);
		self.capture_stdout_hidden().capture_stderr_apart()
	}

	pub(super) const fn capture_stderr_apart(mut self) -> Self {
		self.stderr_capture = StderrCapture::Apart;
		self
	}

	pub(super) const fn capture_stdout(mut self) -> Self {
		self.capture_stdout = true;
		self
	}

	pub(super) const fn capture_stdout_hidden(mut self) -> Self {
		self.hide_stdout = true;
		self.capture_stdout().without_passthrough()
	}

	pub(super) const fn captures_stderr_apart(self) -> bool {
		matches!(self.stderr_capture, StderrCapture::Apart)
	}

	pub(super) const fn captures_stdout(self) -> bool {
		self.capture_stdout
	}

	pub(super) const fn hides_stdout(self) -> bool {
		self.hide_stdout
	}

	pub(super) const fn interactive(mut self, interactive: bool) -> Self {
		if interactive && matches!(self.screen, Screen::Terminal) {
			self.screen = Screen::Interactive;
		}
		self
	}

	pub(super) const fn is_attached(self) -> bool {
		matches!(self.interaction, Interaction::Attached)
	}

	pub(super) const fn new() -> Self {
		Self {
			capture_stdout: false,
			hide_stdout: false,
			interaction: Interaction::Recorded,
			quiet_limit: None,
			screen: Screen::Pipe,
			stderr_capture: StderrCapture::Discarded,
		}
	}

	pub(super) const fn on_terminal(mut self, on_terminal: bool) -> Self {
		self.screen = if on_terminal {
			Screen::Terminal
		} else {
			Screen::Pipe
		};
		self
	}

	pub(super) const fn passthrough(mut self) -> Self {
		if !self.hide_stdout {
			self.interaction = Interaction::Passthrough;
		}
		self
	}

	pub(super) const fn quiet_limit(self) -> Option<u64> {
		self.quiet_limit
	}

	pub(super) const fn wiring(self) -> Wiring {
		if self.quiet_limit.is_some() {
			return Wiring::Pipe;
		}
		Wiring::of(self.interaction, self.screen, self.capture_stdout)
	}

	pub(super) const fn without_passthrough(mut self) -> Self {
		self.interaction = self.interaction.without_passthrough();
		self
	}
}
