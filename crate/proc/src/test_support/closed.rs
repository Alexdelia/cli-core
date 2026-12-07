use ui::{LogError, TaskOutcome};

use super::block_on::block_on;
use crate::journal::Closing;

pub(crate) fn closed(mut closing: Closing) -> Result<TaskOutcome, LogError> {
	block_on(closing.outcome())
}
