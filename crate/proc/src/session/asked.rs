use jiff::Timestamp;
use ui::AskError;

use super::session_handle::Session;
use super::terminal_access::TerminalAccess;
use crate::runner::LocalFuture;

pub(super) fn asked<'session, T, F>(
	session: &'session Session<'_>,
	ask: impl FnOnce(Timestamp) -> F + 'session,
) -> LocalFuture<'session, Result<T, AskError>>
where
	F: Future<Output = Result<T, AskError>>,
{
	Box::pin(async move {
		let _lease = match session.terminal_lease().await {
			TerminalAccess::Leased(lease) => Some(lease),
			TerminalAccess::Absent => None,
			TerminalAccess::Background => return Err(AskError::NoTerminal),
			TerminalAccess::Cancelled => return Err(AskError::Interrupted),
		};
		let _hold = session.log_hold().hold();
		ask(session.clock().now()).await
	})
}
