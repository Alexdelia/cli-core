use std::io;
use std::pin::Pin;
use std::time::Duration;

use clock::Clock;
use lockfile::{FlockCall, LockFile, SystemFlock};

use super::claim::claimed;
use super::steady_holder::steady_holder;
use super::{FlightHolder, FlightLead, FlightRun};
use crate::place::{Place, retry_missing};

const POLL: Duration = Duration::from_millis(100);

pub type LocalFuture<'future, T> = Pin<Box<dyn Future<Output = T> + 'future>>;

#[derive(Clone, Debug)]
pub struct Flight {
	place: Place,
}

impl Flight {
	pub(crate) const fn at(place: Place) -> Self {
		Self { place }
	}

	fn current_holder(&self) -> io::Result<Option<FlightHolder>> {
		if self.is_held()? {
			self.place
				.open()
				.map(|found| found.as_ref().map(FlightHolder::read))
		} else {
			Ok(None)
		}
	}

	pub fn holder(&self) -> io::Result<Option<FlightHolder>> {
		steady_holder(|| self.current_holder())
	}

	fn is_held(&self) -> io::Result<bool> {
		if self.place.open()?.is_some() {
			LockFile::is_held(self.place.path())
		} else {
			Ok(false)
		}
	}

	pub fn released<'flight>(
		&'flight self,
		clock: &'flight dyn Clock,
	) -> LocalFuture<'flight, io::Result<()>> {
		Box::pin(async move {
			while self.is_held()? {
				clock.sleep(POLL).await;
			}
			Ok(())
		})
	}

	pub fn try_lead(&self, run: &FlightRun) -> io::Result<Option<FlightLead>> {
		self.try_lead_with(run, &SystemFlock)
	}

	pub(super) fn try_lead_with(
		&self,
		run: &FlightRun,
		flock_call: &dyn FlockCall,
	) -> io::Result<Option<FlightLead>> {
		let taken = retry_missing(|| {
			claimed(
				|| self.place.try_exclusive(flock_call),
				|| LockFile::is_held(self.place.path()),
			)
		})?;
		taken.map(|lock| FlightLead::named(lock, run)).transpose()
	}
}
