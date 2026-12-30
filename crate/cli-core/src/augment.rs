use app::AppId;
use clap::Command;

#[cfg(feature = "run-view")]
use crate::run_view_arg::run_view;

#[cfg(feature = "run-view")]
const RUN_VIEW_LIST: [&str; 2] = ["replay", "report"];

#[cfg(feature = "run-view")]
#[must_use]
pub fn augment(command: Command, app: AppId) -> Command {
	RUN_VIEW_LIST.into_iter().fold(command, |augmented, view| {
		if augmented.find_subcommand(view).is_some() {
			augmented.mut_subcommand(view, |subcommand| run_view(subcommand, app))
		} else {
			augmented
		}
	})
}

#[cfg(not(feature = "run-view"))]
#[must_use]
pub const fn augment(command: Command, _app: AppId) -> Command {
	command
}
