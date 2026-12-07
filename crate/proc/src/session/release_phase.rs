use ui::{Fragment, Prose, prose, resource};

use super::session_handle::Session;
use crate::guard::Guard;
use crate::runner::LocalFuture;

const CANCELLED: &str = "cancelled";

pub(super) fn release_phase<'session>(session: &'session Session<'_>) -> LocalFuture<'session, ()> {
	Box::pin(async move {
		session.token_tree().enter_release_phase();
		while let Some(guard) = session.guard_list().pop() {
			let error_list = release(session, guard).await;
			if !error_list.is_empty() {
				session.force_failure();
			}
			for prose in error_list {
				session.error(None, prose);
			}
		}
	})
}

fn release<'session>(
	session: &'session Session<'_>,
	guard: Box<dyn Guard>,
) -> LocalFuture<'session, Vec<Prose>> {
	Box::pin(async move {
		let name = guard.label();
		let label = resource::label(name.clone());
		let (result, error_list) = if cut(session) {
			(CANCELLED, vec![not_released(label)])
		} else {
			match guard.release(session).await {
				Ok(()) => ("released", Vec::new()),
				Err(_) if cut(session) => (CANCELLED, vec![not_released(label)]),
				Err(prose) => ("failed", vec![prose!("cannot release {}", label), prose]),
			}
		};
		tracing::debug!(guard = name.as_str(), result, "guard release");
		error_list
	})
}

fn cut(session: &Session<'_>) -> bool {
	session.token_tree().active().is_cancelled()
}

fn not_released(label: Fragment) -> Prose {
	prose!("{} not released", label)
}
