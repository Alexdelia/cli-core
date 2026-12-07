use std::cell::Cell;

use crate::session::Session;

pub(crate) fn marking(ran: &Cell<bool>) -> impl AsyncFnOnce(&Session<'_>) {
	async move |_| ran.set(true)
}
