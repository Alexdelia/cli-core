use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

use jiff::fmt::strtime;
use jiff::{Timestamp, ZonedDateTime};

use super::run_id_error::RunIdError;
use crate::resource::Label;

const FIRST_SUFFIX: u32 = 1;
const STAMP_FORMAT: &str = "%Y-%m-%dT%H:%M:%S%:z";
const STAMP_LEN: usize = 25;

#[derive(Clone, Debug, Eq)]
pub struct RunId {
	at: ZonedDateTime,
	pid: u32,
	process: Label,
	suffix: u32,
}

impl RunId {
	pub(crate) const fn bump(&mut self) {
		self.suffix = self.suffix.saturating_add(1);
	}

	#[must_use]
	pub const fn new(at: ZonedDateTime, process: Label, pid: u32) -> Self {
		Self {
			at,
			pid,
			process,
			suffix: FIRST_SUFFIX,
		}
	}

	pub(super) const fn number_pair(&self) -> (u32, u32) {
		(self.pid, self.suffix)
	}

	#[must_use]
	pub const fn process(&self) -> &Label {
		&self.process
	}

	#[must_use]
	pub fn timestamp(&self) -> Timestamp {
		self.at.timestamp()
	}
}

impl Display for RunId {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		let suffix = if self.suffix > FIRST_SUFFIX {
			format!("-{}", self.suffix)
		} else {
			String::new()
		};
		write!(
			f,
			"{}_{}_{}{suffix}",
			self.at.strftime(STAMP_FORMAT),
			self.process.as_str(),
			self.pid
		)
	}
}

impl FromStr for RunId {
	type Err = RunIdError;

	fn from_str(text: &str) -> Result<Self, Self::Err> {
		parse(text).ok_or_else(|| RunIdError {
			rejected: text.to_owned(),
		})
	}
}

impl PartialEq for RunId {
	fn eq(&self, other: &Self) -> bool {
		self.to_string() == other.to_string()
	}
}

fn parse(text: &str) -> Option<RunId> {
	let (stamp, rest) = text.split_at_checked(STAMP_LEN)?;
	let (process, tail) = rest.strip_prefix('_')?.rsplit_once('_')?;
	let (pid, suffix) = match tail.split_once('-') {
		Some((pid, suffix)) => (
			pid,
			suffix
				.parse()
				.ok()
				.filter(|&bumped| bumped > FIRST_SUFFIX)?,
		),
		None => (tail, FIRST_SUFFIX),
	};
	let id = RunId {
		at: strtime::parse(STAMP_FORMAT, stamp)
			.and_then(|time| time.to_zoned_datetime())
			.ok()?,
		pid: pid.parse().ok()?,
		process: Label::parse(process).ok()?,
		suffix,
	};
	(id.to_string() == text).then_some(id)
}
