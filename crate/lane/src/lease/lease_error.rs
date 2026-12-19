use std::error::Error as StdError;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use super::lease_holder::Holder;
use super::port_range::PortRange;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Failure {
	Cancelled,
	CorruptHolder { path: PathBuf },
	Held { holder: Option<Holder>, key: String },
	InvalidKey { key: String },
	InvalidRange { range: PortRange },
	Io { kind: io::ErrorKind, path: PathBuf },
	NotLeased { port: u16 },
	PoolExhausted { range: PortRange },
}

impl Failure {
	pub(super) fn io_at(path: &Path) -> impl FnOnce(io::Error) -> Self + '_ {
		move |error| Self::Io {
			kind: error.kind(),
			path: path.to_path_buf(),
		}
	}
}

impl fmt::Display for Failure {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Cancelled => f.write_str("lease acquisition cancelled"),
			Self::CorruptHolder { path } => {
				write!(f, "corrupt lease holder file {path}", path = path.display())
			}
			Self::Held {
				holder: Some(holder),
				key,
			} => write!(
				f,
				"lease `{key}` is held by process {pid} ({owner})",
				pid = holder.pid(),
				owner = holder.owner()
			),
			Self::Held { holder: None, key } => {
				write!(f, "lease `{key}` is held")
			}
			Self::InvalidKey { key } => write!(f, "invalid lease key `{key}`"),
			Self::InvalidRange { range } => write!(f, "invalid port range {range}"),
			Self::Io { kind, path } => {
				write!(
					f,
					"lease io error at {path}: {error}",
					path = path.display(),
					error = io::Error::from(kind)
				)
			}
			Self::NotLeased { port } => write!(f, "port {port} is not leased"),
			Self::PoolExhausted { range } => write!(f, "port range {range} is exhausted"),
		}
	}
}

impl StdError for Failure {}
