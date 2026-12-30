#[cfg(feature = "report")]
mod report;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::Sender;

use jiff::Timestamp;
#[cfg(feature = "report")]
use tokio::sync::Notify;
use tokio::sync::oneshot;
use tokio::sync::oneshot::error::RecvError;
use tokio_util::sync::CancellationToken;
use ui::{AskError, Fragment, Label, Level, Notice, Prose, TaskEnd, TaskId, TaskStart};

#[cfg(feature = "report")]
pub(crate) use self::report::ReportJournal;
use super::ask_request::AskRequest;
use super::entry::Entry;
use super::hand_over_request::HandOverRequest;
use super::message::{MESSAGE_SLOT, Message};
use super::queue_budget::{QueueBudget, QueuePermit};
use crate::error::ProcError;
use crate::runner::ChildChunk;

#[derive(Clone)]
pub(crate) struct Journal {
	broken: CancellationToken,
	budget: QueueBudget,
	#[cfg(feature = "report")]
	live_change: Arc<Notify>,
	next_id: Arc<AtomicU32>,
	run_dir: Arc<Path>,
	sender: Sender<Message>,
}

impl Journal {
	pub(super) fn allocate_id(&self) -> Result<TaskId, ProcError> {
		self.writable()?;
		Ok(TaskId(self.next_id.fetch_add(1, Ordering::Relaxed)))
	}

	fn ask<T, R>(&self, request: R) -> impl Future<Output = Result<T, AskError>> + 'static
	where
		T: 'static,
		R: FnOnce(oneshot::Sender<Result<T, AskError>>) -> AskRequest + 'static,
	{
		let sender = self.sender.clone();
		async move {
			let (reply, answer) = oneshot::channel();
			drop(sender.send(Message::Ask(request(reply))));
			answer.await.unwrap_or_else(unanswered)
		}
	}

	pub(crate) fn check_size(&self, at: Timestamp) {
		self.send(Entry::SizeCheck { at });
	}

	pub(crate) fn confirm(
		&self,
		at: Timestamp,
		question: Vec<Fragment>,
	) -> impl Future<Output = Result<bool, AskError>> + 'static {
		self.ask(move |reply| AskRequest::Confirm {
			at,
			question,
			reply,
		})
	}

	pub(crate) fn debug(&self, at: Timestamp, level: Level, target: String, message: String) {
		self.send(Entry::Debug {
			at,
			level,
			message,
			target,
		});
	}

	pub(crate) fn draw(&self, byte_list: Vec<u8>, permit: QueuePermit) {
		self.send(Entry::Draw { byte_list, permit });
	}

	pub(crate) fn error<N>(&self, at: Timestamp, task: Option<TaskId>, notice: N)
	where
		N: Into<Notice>,
	{
		self.send(Entry::Error {
			at,
			notice: notice.into(),
			task,
		});
	}

	pub(crate) fn fact(&self, at: Timestamp, id: TaskId, fact: Prose) {
		self.send(Entry::Fact { at, fact, id });
	}

	pub(crate) fn finish_task(&self, at: Timestamp, id: TaskId, end: TaskEnd) {
		self.send(Entry::FinishTask { at, end, id });
	}

	pub(crate) fn flushed(&self) -> impl Future<Output = ()> + 'static {
		let sender = self.sender.clone();
		async move {
			let (done, flushed) = oneshot::channel();
			drop(sender.send(Message::Flush(done)));
			let _flushed = flushed.await;
		}
	}

	pub(crate) fn hand_over(
		&self,
		at: Timestamp,
	) -> impl Future<Output = oneshot::Sender<()>> + 'static {
		let sender = self.sender.clone();
		async move {
			let (lease, release) = oneshot::channel();
			let (ready, handed) = oneshot::channel();
			let request = HandOverRequest::new(at, ready, release);
			drop(sender.send(Message::HandOver(request)));
			let _handed = handed.await;
			lease
		}
	}

	pub(crate) fn hold_live(&self, at: Timestamp) {
		self.send(Entry::HoldLive { at });
	}

	pub(crate) fn info(&self, at: Timestamp, task: Option<TaskId>, fragment_list: Vec<Fragment>) {
		self.send(Entry::Info {
			at,
			fragment_list,
			task,
		});
	}

	pub(crate) fn log_failed(&self, at: Timestamp, error: io::Error) {
		self.send(Entry::LogFailed { at, error });
	}

	pub(crate) fn log_path(&self, task: TaskId) -> impl Future<Output = Option<PathBuf>> + 'static {
		let sender = self.sender.clone();
		async move {
			let (reply, answer) = oneshot::channel();
			drop(sender.send(Message::LogPath { reply, task }));
			answer.await.ok().flatten()
		}
	}

	pub(crate) fn log_pointer(&self, at: Timestamp, task: Option<TaskId>, label: Label) {
		self.send(Entry::LogPointer { at, label, task });
	}

	pub(super) fn new(
		sender: Sender<Message>,
		broken: CancellationToken,
		budget: QueueBudget,
		run_dir: PathBuf,
	) -> Self {
		Self {
			broken,
			budget,
			#[cfg(feature = "report")]
			live_change: Arc::default(),
			next_id: Arc::default(),
			run_dir: run_dir.into(),
			sender,
		}
	}

	pub(crate) fn output(&self, at: Timestamp, id: TaskId, chunk: ChildChunk, permit: QueuePermit) {
		self.send(Entry::Output {
			at,
			chunk,
			id,
			permit,
		});
	}

	pub(crate) fn pick(
		&self,
		at: Timestamp,
		item_list: Vec<Fragment>,
	) -> impl Future<Output = Result<Option<usize>, AskError>> + 'static {
		self.ask(move |reply| AskRequest::Pick {
			at,
			item_list,
			reply,
		})
	}

	pub(crate) fn release_live(&self, at: Timestamp) {
		self.send(Entry::ReleaseLive { at });
	}

	#[cfg(feature = "report")]
	pub(crate) const fn report(&self) -> ReportJournal<'_> {
		ReportJournal::new(self)
	}

	pub(crate) fn reserve(&self, byte_count: usize) -> impl Future<Output = QueuePermit> + 'static {
		self.budget.reserve(byte_count)
	}

	pub(crate) fn reserve_chunk(
		&self,
		chunk: &ChildChunk,
	) -> impl Future<Output = QueuePermit> + 'static {
		self.budget.reserve(chunk_cost(chunk))
	}

	pub(crate) fn reserve_chunk_now(&self, chunk: &ChildChunk) -> QueuePermit {
		self.budget.reserve_now(chunk_cost(chunk))
	}

	pub(crate) fn reserve_raw(
		&self,
		byte_list: &[u8],
	) -> impl Future<Output = QueuePermit> + 'static {
		self.budget
			.reserve(byte_list.len().saturating_add(MESSAGE_SLOT))
	}

	pub(crate) fn run_dir(&self) -> &Path {
		&self.run_dir
	}

	pub(crate) fn run_tick(&self, at: Timestamp, permit: QueuePermit) {
		self.send(Entry::RunTick { at, permit });
	}

	pub(super) fn send(&self, entry: Entry) {
		let _unreceived = self.sender.send(Message::Entry(entry));
	}

	pub(crate) fn start(&self, at: Timestamp, start: TaskStart) -> Result<TaskId, ProcError> {
		let id = self.allocate_id()?;
		self.sender
			.send(Message::Entry(Entry::Task {
				at,
				id,
				start: Box::new(start),
			}))
			.map_err(log_broken)?;
		#[cfg(feature = "report")]
		self.live_change.notify_one();
		Ok(id)
	}

	pub(crate) fn tick(&self, at: Timestamp, id: TaskId) {
		self.send(Entry::Tick { at, id });
	}

	pub(crate) fn warn<N>(&self, at: Timestamp, task: Option<TaskId>, notice: N)
	where
		N: Into<Notice>,
	{
		self.send(Entry::Warn {
			at,
			notice: notice.into(),
			task,
		});
	}

	pub(crate) fn writable(&self) -> Result<(), ProcError> {
		if self.broken.is_cancelled() {
			return Err(ProcError::LogBroken);
		}
		Ok(())
	}
}

fn chunk_cost(chunk: &ChildChunk) -> usize {
	chunk.byte_len().saturating_add(MESSAGE_SLOT)
}

fn log_broken<T>(_: T) -> ProcError {
	ProcError::LogBroken
}

fn unanswered<T>(_: RecvError) -> Result<T, AskError> {
	Err(AskError::Io(io::Error::from(io::ErrorKind::BrokenPipe)))
}
