use rustix::process::Pid;
use tokio::process::Child as Process;

pub(super) fn process_pid(process: &Process) -> Option<Pid> {
	process
		.id()
		.and_then(|id| i32::try_from(id).ok())
		.and_then(Pid::from_raw)
}
