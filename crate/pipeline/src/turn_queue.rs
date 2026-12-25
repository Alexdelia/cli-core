use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use clock::Clock;
use futures::future::LocalBoxFuture;
use lockfile::LockFile;

use crate::Grant;
use crate::retry_backoff::RetryBackoff;
use crate::turn_ticket::TurnTicket;
use crate::until_taken::until_taken;

const JOIN_FILE: &str = "queue.lock";
const QUEUE_DIR: &str = "queue";
const TICKET_SUFFIX: &str = ".lock";
const TURN_FILE: &str = "turn.lock";

pub(crate) struct TurnQueue<'this> {
	clock: &'this dyn Clock,
	slot_dir: &'this Path,
}

impl<'this> TurnQueue<'this> {
	fn front_before(&self, ticket: &TurnTicket) -> io::Result<Option<PathBuf>> {
		let mut number_list = self.number_list()?;
		number_list.retain(|number| *number < ticket.number());
		number_list.sort_unstable();
		for number in number_list {
			let path = self.ticket_path(number);
			if !LockFile::remove_if_free(&path)? {
				return Ok(Some(path));
			}
		}
		Ok(None)
	}

	fn front_ticket(&self) -> LocalBoxFuture<'_, io::Result<TurnTicket>> {
		Box::pin(async move {
			fs::create_dir_all(self.slot_dir.join(QUEUE_DIR))?;
			let ticket = self.until_queued(|| self.try_join()).await?;
			while let Some(front) = self.front_before(&ticket)? {
				self.until_queued(move || once_left(&front)).await?;
			}
			Ok(ticket)
		})
	}

	pub(crate) const fn new(slot_dir: &'this Path, clock: &'this dyn Clock) -> Self {
		Self { clock, slot_dir }
	}

	fn number_list(&self) -> io::Result<Vec<u64>> {
		fs::read_dir(self.slot_dir.join(QUEUE_DIR)).map(|entry_list| {
			entry_list
				.flatten()
				.filter_map(|entry| ticket_number(&entry.file_name()))
				.collect()
		})
	}

	pub(crate) fn take_turn(&self) -> LocalBoxFuture<'_, io::Result<Grant>> {
		Box::pin(async move {
			let ticket = self.front_ticket().await.ok();
			let turn_path = self.slot_dir.join(TURN_FILE);
			let turn = self
				.until_queued(|| LockFile::try_exclusive(&turn_path))
				.await?;
			drop(ticket);
			Ok(Grant::holding(turn))
		})
	}

	fn ticket_path(&self, number: u64) -> PathBuf {
		self.slot_dir.join(QUEUE_DIR).join(ticket_name(number))
	}

	fn try_join(&self) -> io::Result<Option<TurnTicket>> {
		let Some(joining) = LockFile::try_exclusive(&self.slot_dir.join(JOIN_FILE))? else {
			return Ok(None);
		};
		let last = self.number_list()?.into_iter().max();
		let number = last.map_or(0, |taken| taken.saturating_add(1));
		let ticket = TurnTicket::try_take(self.ticket_path(number), number);
		drop(joining);
		ticket
	}

	fn until_queued<'wait, Taken>(
		&'wait self,
		attempt: impl FnMut() -> io::Result<Option<Taken>> + 'wait,
	) -> LocalBoxFuture<'wait, io::Result<Taken>> {
		until_taken(self.clock, RetryBackoff::for_queue(), attempt)
	}
}

fn once_left(front: &Path) -> io::Result<Option<()>> {
	LockFile::is_held(front).map(|held| (!held).then_some(()))
}

fn ticket_name(number: u64) -> String {
	format!("{number}{TICKET_SUFFIX}")
}

fn ticket_number(file_name: &OsStr) -> Option<u64> {
	let name = file_name.to_str()?;
	let number = name.strip_suffix(TICKET_SUFFIX)?.parse().ok()?;
	(ticket_name(number) == name).then_some(number)
}
