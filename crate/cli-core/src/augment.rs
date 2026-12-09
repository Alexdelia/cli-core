use app::AppId;

#[must_use]
pub const fn augment(command: clap::Command, _app: AppId) -> clap::Command {
	command
}
