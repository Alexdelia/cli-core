use tokio_util::sync::CancellationToken;

use super::block_on::block_on;

pub(crate) fn wait_cancelled(token: &CancellationToken) {
	block_on(token.cancelled());
}
