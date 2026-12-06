use std::io;
use std::path::PathBuf;

use crate::event_log::LogError;
use crate::run_dir::CreateError;

#[test]
fn log_error_message_names_the_cause() {
	let create = LogError::from(CreateError {
		dir: PathBuf::from("/tmp/x"),
		source: io::Error::from(io::ErrorKind::PermissionDenied),
	});
	assert_eq!(
		create.to_string(),
		"cannot create run log in /tmp/x: permission denied"
	);
	assert_eq!(
		LogError::append(io::Error::from(io::ErrorKind::StorageFull)).to_string(),
		"cannot append to the event log: no storage space"
	);
	assert_eq!(
		LogError::sink(io::Error::from(io::ErrorKind::BrokenPipe)).to_string(),
		"cannot write output: broken pipe"
	);
}

#[test]
fn only_a_broken_output_pipe_is_quiet() {
	let broken = || io::Error::from(io::ErrorKind::BrokenPipe);
	assert!(LogError::sink(broken()).is_broken_pipe());
	assert!(!LogError::sink(io::Error::from(io::ErrorKind::StorageFull)).is_broken_pipe());
	assert!(!LogError::append(broken()).is_broken_pipe());
}
