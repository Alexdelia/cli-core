use jiff::Timestamp;
use tokio::sync::oneshot::Sender;
use ui::{AskError, Fragment};

pub(super) enum AskRequest {
	Confirm {
		at: Timestamp,
		question: Vec<Fragment>,
		reply: Sender<Result<bool, AskError>>,
	},
	Pick {
		at: Timestamp,
		item_list: Vec<Fragment>,
		reply: Sender<Result<Option<usize>, AskError>>,
	},
}
