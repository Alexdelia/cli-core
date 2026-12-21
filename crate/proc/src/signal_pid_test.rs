use rustix::io::Errno;

use crate::{kill_group, terminate_group, terminate_pid};

const ABOVE_PID_MAX: u32 = 1 << 22;

#[test]
fn pid_out_of_range_is_invalid() {
	for pid in [0_u32, u32::MAX, 1_u32 << 31_u32] {
		for error in [
			terminate_pid(pid).unwrap_err(),
			terminate_group(pid).unwrap_err(),
			kill_group(pid).unwrap_err(),
		] {
			assert_eq!(error.raw_os_error(), Some(Errno::INVAL.raw_os_error()));
		}
	}
}

#[test]
fn pid_above_pid_max_is_absent() {
	for error in [
		terminate_pid(ABOVE_PID_MAX).unwrap_err(),
		terminate_group(ABOVE_PID_MAX).unwrap_err(),
		kill_group(ABOVE_PID_MAX).unwrap_err(),
	] {
		assert_eq!(error.raw_os_error(), Some(Errno::SRCH.raw_os_error()));
	}
}
