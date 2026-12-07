use super::TokenTree;
use crate::runner::LocalFuture;
use crate::signal_source::InterruptStream;

pub(crate) fn watch<'watch>(
	stream: &'watch mut (dyn InterruptStream + '_),
	tree: &'watch TokenTree,
) -> LocalFuture<'watch, ()> {
	Box::pin(async move {
		while let Some(interrupt) = stream.next().await {
			tree.interrupt(interrupt);
		}
	})
}
