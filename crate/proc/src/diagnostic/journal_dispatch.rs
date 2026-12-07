use std::sync::Arc;

use clock::Clock;
use tracing::subscriber::{DefaultGuard, set_default};
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::registry;

use super::journal_layer::JournalLayer;
use crate::journal::Journal;

#[must_use]
pub fn default_log_filter() -> Targets {
	Targets::new().with_default(LevelFilter::DEBUG)
}

pub(crate) fn journal_dispatch(
	journal: Journal,
	clock: Arc<dyn Clock>,
	filter: Targets,
) -> DefaultGuard {
	let subscriber = registry()
		.with(filter)
		.with(JournalLayer::new(journal, clock));
	set_default(subscriber)
}
