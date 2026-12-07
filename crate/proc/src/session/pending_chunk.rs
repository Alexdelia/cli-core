use std::future;
use std::pin::Pin;

use jiff::Timestamp;
use ui::TaskId;

use crate::journal::{Journal, QueuePermit};
use crate::runner::ChildChunk;

pub(super) enum Held {
	Chunk(ChildChunk),
	Raw(Vec<u8>),
}

impl Held {
	pub(super) fn send(self, journal: &Journal, at: Timestamp, id: TaskId, permit: QueuePermit) {
		match self {
			Self::Chunk(chunk) => journal.output(at, id, chunk, permit),
			Self::Raw(byte_list) => journal.draw(byte_list, permit),
		}
	}
}

type Admitted = (Timestamp, Held, QueuePermit);

type Admission = Pin<Box<dyn Future<Output = Admitted> + Send>>;

#[derive(Default)]
pub(super) struct PendingChunk(Option<Admission>);

impl PendingChunk {
	pub(super) async fn admitted(&mut self) -> Admitted {
		match self.0.as_mut() {
			Some(admission) => {
				let admitted = admission.await;
				self.0 = None;
				admitted
			}
			None => future::pending().await,
		}
	}

	pub(super) fn hold(&mut self, journal: &Journal, at: Timestamp, chunk: ChildChunk) {
		let reservation = journal.reserve_chunk(&chunk);
		self.wait(at, Held::Chunk(chunk), reservation);
	}

	pub(super) fn hold_raw(&mut self, journal: &Journal, at: Timestamp, byte_list: Vec<u8>) {
		let reservation = journal.reserve_raw(&byte_list);
		self.wait(at, Held::Raw(byte_list), reservation);
	}

	fn wait(
		&mut self,
		at: Timestamp,
		held: Held,
		reservation: impl Future<Output = QueuePermit> + Send + 'static,
	) {
		self.0 = Some(Box::pin(async move { (at, held, reservation.await) }));
	}

	pub(super) const fn waiting(&self) -> bool {
		self.0.is_some()
	}
}
