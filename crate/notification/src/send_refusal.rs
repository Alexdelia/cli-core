use proc::{SpawnError, spawn_refusal_help, spawn_refusal_prose};
use ui::resource::io_error;
use ui::{Notice, prose};

use crate::notify_program::NOTIFY_SEND;

pub(crate) fn send_refusal(error: &SpawnError) -> Notice {
	spawn_refusal_help(error).map_or_else(
		|| Notice::from(prose!("cannot notify: {}", io_error(&error.source))),
		|help| Notice {
			help: Some(help),
			prose: spawn_refusal_prose(&[NOTIFY_SEND.to_owned()], error),
		},
	)
}
