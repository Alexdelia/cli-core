use super::launched::Launched;

#[test]
fn fixed_launch_is_running_or_gone() {
	assert!(!Launched::running().exited());
	assert!(Launched::gone().exited());
}
