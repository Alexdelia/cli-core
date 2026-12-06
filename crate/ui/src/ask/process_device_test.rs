use std::os::fd::AsRawFd as _;

use super::process_device::ProcessDevice;
use super::prompt_device::PromptDevice as _;

#[test]
fn process_device_is_stdin_and_stderr() {
	assert_eq!(ProcessDevice.input().as_raw_fd(), 0_i32);
	assert_eq!(ProcessDevice.output().as_raw_fd(), 2_i32);
}
