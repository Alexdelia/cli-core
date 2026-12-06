use super::docker_leaf::{DockerContainer, DockerDaemon, DockerImage};
use crate::fragment::Fragment;
use crate::style_key::StyleKey;

pub const MARK: StyleKey = StyleKey::new("tool.docker");
pub const NAME: StyleKey = StyleKey::new("docker.name");

#[must_use]
pub fn daemon() -> Fragment {
	Fragment::from(DockerDaemon)
}

#[must_use]
pub fn image(name: &str) -> Fragment {
	Fragment::from(DockerImage(name.to_owned()))
}

#[must_use]
pub fn container(name: &str) -> Fragment {
	Fragment::from(DockerContainer(name.to_owned()))
}
