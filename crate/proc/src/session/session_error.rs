use std::io;

use ui::LogError;

#[derive(Debug)]
pub enum SessionError {
	Listen(io::Error),
	Log(LogError),
}
