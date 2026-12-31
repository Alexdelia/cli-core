use app::test_support::sandbox::Sandbox;

use crate::can_notify;
use crate::test_support::installed_notify_send::installed_notify_send;

#[test]
fn application_can_notify_when_notify_send_is_on_its_path() {
	let mut sandbox = Sandbox::new().unwrap();
	assert!(!can_notify(&sandbox.env));
	installed_notify_send(&mut sandbox);
	assert!(can_notify(&sandbox.env));
}
