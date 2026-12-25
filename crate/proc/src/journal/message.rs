use std::path::PathBuf;

use tokio::sync::oneshot::Sender;
use ui::TaskId;

use super::ask_request::AskRequest;
use super::close_request::CloseRequest;
use super::entry::Entry;
use super::hand_over_request::HandOverRequest;

pub(super) const MESSAGE_SLOT: usize = size_of::<Message>();

pub(super) enum Message {
	Ask(AskRequest),
	Close(CloseRequest),
	Entry(Entry),
	Flush(Sender<()>),
	HandOver(HandOverRequest),
	LogPath {
		reply: Sender<Option<PathBuf>>,
		task: TaskId,
	},
}
