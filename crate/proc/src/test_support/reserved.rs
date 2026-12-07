use std::pin::pin;

use super::poll_once::poll_once;
use crate::journal::{Journal, QueuePermit};

pub(crate) fn reserved(journal: &Journal, byte_count: usize) -> QueuePermit {
	poll_once(pin!(journal.reserve(byte_count))).unwrap()
}
