use std::io;

#[derive(Debug)]
pub enum AskError {
	Interrupted,
	Io(io::Error),
	NoTerminal,
}

impl From<io::Error> for AskError {
	fn from(error: io::Error) -> Self {
		if error.kind() == io::ErrorKind::Interrupted {
			Self::Interrupted
		} else {
			Self::Io(error)
		}
	}
}

impl From<AskError> for io::Error {
	fn from(ask: AskError) -> Self {
		match ask {
			AskError::Interrupted => Self::from(io::ErrorKind::Interrupted),
			AskError::Io(source) => source,
			AskError::NoTerminal => Self::from(io::ErrorKind::NotConnected),
		}
	}
}
