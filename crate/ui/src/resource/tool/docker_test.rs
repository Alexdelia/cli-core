use super::docker::image;
use crate::test_support::shown::plain;

#[test]
fn docker_image_hides_control_character() {
	assert_eq!(plain(image("demo-dump:a\nb")), "docker demo-dump:a\\nb");
}
