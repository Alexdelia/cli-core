use crate::AppId;

pub type Augment = fn(clap::Command, AppId) -> clap::Command;

#[must_use]
pub const fn unaugmented(command: clap::Command, _app: AppId) -> clap::Command {
	command
}
