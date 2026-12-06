use serde::{Deserialize, Serialize};

use super::docker::{MARK, NAME};
use crate::leaf::Leaf;
use crate::resource::visible_text::visible;
use crate::span::Span;

const DAEMON: &str = "daemon";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DockerContainer(pub String);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DockerDaemon;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DockerImage(pub String);

impl Leaf for DockerContainer {
	const PATH: &'static str = "docker.container";

	fn span_list(&self) -> Vec<Span> {
		marked(&visible(&self.0))
	}
}

impl Leaf for DockerDaemon {
	const PATH: &'static str = "docker.daemon";

	fn span_list(&self) -> Vec<Span> {
		marked(DAEMON)
	}
}

impl Leaf for DockerImage {
	const PATH: &'static str = "docker.image";

	fn span_list(&self) -> Vec<Span> {
		marked(&visible(&self.0))
	}
}

fn marked(name: &str) -> Vec<Span> {
	vec![
		Span::Mark { style: MARK },
		Span::text(NAME, format!(" {name}")),
	]
}
