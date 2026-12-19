use std::io;
#[cfg(feature = "report")]
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::Sender;
#[cfg(feature = "report")]
use std::time::Duration;

use jiff::Timestamp;
use tokio::sync::oneshot;
use tokio::sync::oneshot::error::RecvError;
use tokio_util::sync::CancellationToken;
use ui::{AskError, Fragment, Label, Level, Notice, TaskEnd, TaskId, TaskStart};
#[cfg(feature = "report")]
use ui::{ReportDetailBlock, ReportOutcome, ReportProgress, ReportRowId};

use super::ask_request::AskRequest;
use super::entry::Entry;
use super::hand_over_request::HandOverRequest;
use super::message::{MESSAGE_SLOT, Message};
use super::queue_budget::{QueueBudget, QueuePermit};
#[cfg(feature = "report")]
use super::report_entry::ReportEntry;
use crate::error::ProcError;
use crate::runner::ChildChunk;

#[derive(Clone)]
pub(crate) struct Journal {
	broken: CancellationToken,
	budget: QueueBudget,
	next_id: Arc<AtomicU32>,
	sender: Sender<Message>,
}

impl Journal {
	fn allocate_id(&self) -> Result<TaskId, ProcError> {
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
			let _unreceived = sender.send(Message::Ask(request(reply)));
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

	pub(crate) fn finish_task(&self, at: Timestamp, id: TaskId, end: TaskEnd) {
		self.send(Entry::FinishTask { at, end, id });
	}

	pub(crate) fn flushed(&self) -> impl Future<Output = ()> + 'static {
		let sender = self.sender.clone();
		async move {
			let (done, flushed) = oneshot::channel();
			let _unreceived = sender.send(Message::Flush(done));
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
			let _unreceived =
				sender.send(Message::HandOver(HandOverRequest::new(at, ready, release)));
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

	pub(crate) fn log_pointer(&self, at: Timestamp, task: Option<TaskId>, label: Label) {
		self.send(Entry::LogPointer { at, label, task });
	}

	pub(super) fn new(
		sender: Sender<Message>,
		broken: CancellationToken,
		budget: QueueBudget,
	) -> Self {
		Self {
			broken,
			budget,
			next_id: Arc::default(),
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
	pub(crate) fn report_detail(&self, at: Timestamp, id: ReportRowId, block: ReportDetailBlock) {
		self.send(Entry::Report(ReportEntry::Detail {
			at,
			block: Box::new(block),
			id,
		}));
	}

	#[cfg(feature = "report")]
	pub(crate) fn report_finished(
		&self,
		at: Timestamp,
		id: ReportRowId,
		outcome: ReportOutcome,
		duration: Duration,
	) {
		self.send(Entry::Report(ReportEntry::RowFinished {
			at,
			duration,
			id,
			outcome,
		}));
	}

	#[cfg(feature = "report")]
	pub(crate) fn report_log_pointer(&self, at: Timestamp, id: ReportRowId, path: PathBuf) {
		self.send(Entry::Report(ReportEntry::LogPointer { at, id, path }));
	}

	#[cfg(feature = "report")]
	pub(crate) fn report_progress(&self, at: Timestamp, id: ReportRowId, progress: ReportProgress) {
		self.send(Entry::Report(ReportEntry::Progress {
			at,
			id,
			progress: Box::new(progress),
		}));
	}

	#[cfg(feature = "report")]
	pub(crate) fn report_row(&self) -> Result<ReportRowId, ProcError> {
		self.allocate_id().map(ReportRowId)
	}

	#[cfg(feature = "report")]
	pub(crate) fn report_started(&self, at: Timestamp, id: ReportRowId, label: Label) {
		self.send(Entry::Report(ReportEntry::RowStarted { at, id, label }));
	}

	#[cfg(feature = "report")]
	pub(crate) fn report_waiting(&self, at: Timestamp, id: ReportRowId, label: Label) {
		self.send(Entry::Report(ReportEntry::RowWaiting { at, id, label }));
	}

	pub(crate) fn reserve(&self, byte_count: usize) -> impl Future<Output = QueuePermit> + 'static {
		self.budget.reserve(byte_count)
	}

	pub(crate) fn reserve_chunk(
		&self,
		chunk: &ChildChunk,
	) -> impl Future<Output = QueuePermit> + 'static {
		self.budget
			.reserve(chunk.byte_len().saturating_add(MESSAGE_SLOT))
	}

	pub(crate) fn reserve_raw(
		&self,
		byte_list: &[u8],
	) -> impl Future<Output = QueuePermit> + 'static {
		self.budget
			.reserve(byte_list.len().saturating_add(MESSAGE_SLOT))
	}

	pub(crate) fn run_tick(&self, at: Timestamp, permit: QueuePermit) {
		self.send(Entry::RunTick { at, permit });
	}

	fn send(&self, entry: Entry) {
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
			.map(|()| id)
			.map_err(log_broken)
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

fn log_broken<T>(_: T) -> ProcError {
	ProcError::LogBroken
}

fn unanswered<T>(_: RecvError) -> Result<T, AskError> {
	Err(AskError::Io(io::Error::from(io::ErrorKind::BrokenPipe)))
}
