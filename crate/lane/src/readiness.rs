use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ReadinessState {
	Failed(String),
	Ready,
	Waiting,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Readiness {
	label: String,
	state: ReadinessState,
}

impl Readiness {
	#[must_use]
	pub fn failed<Label, Reason>(label: Label, reason: Reason) -> Self
	where
		Label: Into<String>,
		Reason: Into<String>,
	{
		Self {
			label: label.into(),
			state: ReadinessState::Failed(reason.into()),
		}
	}

	#[must_use]
	pub const fn is_ready(&self) -> bool {
		matches!(self.state, ReadinessState::Ready)
	}

	#[must_use]
	pub fn label(&self) -> &str {
		&self.label
	}

	pub fn mark_ready(&mut self) {
		self.state = ReadinessState::Ready;
	}

	#[must_use]
	pub fn ready<Label>(label: Label) -> Self
	where
		Label: Into<String>,
	{
		Self {
			label: label.into(),
			state: ReadinessState::Ready,
		}
	}

	#[must_use]
	pub const fn state(&self) -> &ReadinessState {
		&self.state
	}

	#[must_use]
	pub fn waiting<Label>(label: Label) -> Self
	where
		Label: Into<String>,
	{
		Self {
			label: label.into(),
			state: ReadinessState::Waiting,
		}
	}
}
