use ui::{LogError, TaskOutcome};

use crate::cancel::TokenTree;
use crate::journal::Closing;
use crate::runner::LocalFuture;
use crate::signal_source::InterruptStream;

pub(super) fn drain_log<'drain>(
	mut closing: Closing,
	stream: &'drain mut (dyn InterruptStream + '_),
	tree: &'drain TokenTree,
) -> LocalFuture<'drain, Result<TaskOutcome, LogError>> {
	Box::pin(async move {
		loop {
			tokio::select! {
				biased;
				outcome = closing.outcome() => return outcome,
				Some(interrupt) = stream.next() => {
					let accepted = if tree.first().is_some() {
						closing.abandon_output()
					} else {
						closing.fail()
					};
					if accepted {
						tree.interrupt(interrupt);
					}
				}
			}
		}
	})
}
