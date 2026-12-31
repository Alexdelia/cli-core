use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use clock::{Clock, SystemClock};
use jiff::Timestamp;

use crate::place::{Area, Place};
use crate::{
	Flight, Key, Ledger, LedgerState, StoreSize, SweepReport, ledger, record, sweep, value,
};

const VERSION_DIR: &str = "v1";

#[derive(Clone)]
pub struct Store {
	clock: Arc<dyn Clock>,
	root: PathBuf,
}

impl Store {
	pub fn change_record(
		&self,
		work: &Key,
		change: &dyn Fn(Option<&[u8]>) -> Vec<u8>,
		now: Timestamp,
	) -> io::Result<()> {
		record::change_record(&self.place(Area::Record, work), change, now)
	}

	pub fn clear(&self) -> io::Result<StoreSize> {
		sweep::clear(&self.version_dir())
	}

	#[must_use]
	pub fn flight(&self, key: &Key) -> Flight {
		Flight::at(self.place(Area::Flight, key))
	}

	pub fn ledger(&self, key: &Key) -> io::Result<Ledger> {
		Ledger::load(self.place(Area::Ledger, key), self.clock.now())
	}

	pub fn ledger_state(&self, key: &Key, now: Timestamp) -> io::Result<Option<LedgerState>> {
		ledger::young_state(&self.place(Area::Ledger, key), now)
	}

	#[must_use]
	pub fn open(root: &Path) -> Self {
		Self::open_with_clock(root, Arc::new(SystemClock::start()))
	}

	#[must_use]
	pub fn open_with_clock(root: &Path, clock: Arc<dyn Clock>) -> Self {
		Self {
			clock,
			root: root.to_path_buf(),
		}
	}

	fn place(&self, area: Area, key: &Key) -> Place {
		Place::new(&self.version_dir(), area, key)
	}

	pub fn push_record(
		&self,
		work: &Key,
		byte_list: &[u8],
		limit: usize,
		now: Timestamp,
	) -> io::Result<()> {
		record::push_record(&self.place(Area::Record, work), byte_list, limit, now)
	}

	pub fn put_value(&self, key: &Key, byte_list: &[u8]) -> io::Result<()> {
		value::put_value(&self.place(Area::Value, key), byte_list)
	}

	pub fn record_list(&self, work: &Key) -> io::Result<Vec<Vec<u8>>> {
		record::record_list(&self.place(Area::Record, work), self.clock.now())
	}

	pub fn remove_value(&self, key: &Key) -> io::Result<bool> {
		self.place(Area::Value, key).remove()
	}

	#[must_use]
	pub fn root(&self) -> &Path {
		&self.root
	}

	pub fn size(&self) -> io::Result<StoreSize> {
		sweep::size(&self.version_dir())
	}

	pub fn sweep(&self, now: Timestamp, retention: Duration) -> io::Result<SweepReport> {
		sweep::sweep(&self.version_dir(), now, retention)
	}

	#[must_use]
	pub fn sweep_due(&self, now: Timestamp) -> bool {
		sweep::sweep_due(&self.version_dir(), now)
	}

	pub fn value(&self, key: &Key, now: Timestamp) -> io::Result<Option<Vec<u8>>> {
		self.place(Area::Value, key).read_sealed(now)
	}

	fn version_dir(&self) -> PathBuf {
		self.root.join(VERSION_DIR)
	}
}

impl fmt::Debug for Store {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("Store")
			.field("root", &self.root)
			.finish_non_exhaustive()
	}
}
