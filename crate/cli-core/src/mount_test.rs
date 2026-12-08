use crate::Mount;

#[test]
fn mount_debug_names_the_mount() {
	assert_eq!(format!("{:?}", Mount::DEFAULT), "Mount { .. }");
}
