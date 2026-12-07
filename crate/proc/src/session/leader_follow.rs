use std::path::Path;
use std::time::Duration;

use jiff::Timestamp;
use ui::RenderError;

use super::leader_tail::LeaderTail;
use super::session_handle::Session;
use super::task_echo::TaskEcho;
use crate::runner::LocalFuture;

const WAIT_SLICE: Duration = Duration::from_millis(100);

pub(super) fn follow_leader<'follow>(
	session: &'follow Session<'_>,
	run_dir: &'follow Path,
	label_prefix: &'follow str,
	started: Timestamp,
	released: &'follow dyn Fn() -> bool,
) -> LocalFuture<'follow, Result<(), RenderError>> {
	Box::pin(async move {
		let mut echo = TaskEcho::new(label_prefix, started);
		let mut tail = LeaderTail::default();
		loop {
			let released_now = released();
			tail = drained(session, &mut echo, tail, run_dir).await;
			if session.token_tree().proceed().is_err() {
				break;
			}
			session.clock().sleep(WAIT_SLICE).await;
			if released_now {
				tail = drained(session, &mut echo, tail, run_dir).await;
				break;
			}
		}
		echo.abandon(session);
		tail.ended()
	})
}

fn drained<'drain, 'session>(
	session: &'session Session<'_>,
	echo: &'drain mut TaskEcho<'session>,
	tail: LeaderTail,
	run_dir: &'drain Path,
) -> LocalFuture<'drain, LeaderTail>
where
	'session: 'drain,
{
	Box::pin(async move {
		let mut opened = tail.opened(run_dir);
		while let Some(record) = opened.next_record(run_dir) {
			if let Some((id, chunk)) = echo.echoed(session, &record) {
				let permit = session.journal().reserve_chunk(&chunk).await;
				session
					.journal()
					.output(session.clock().now(), id, chunk, permit);
			}
		}
		opened
	})
}
