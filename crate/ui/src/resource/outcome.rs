use serde::{Deserialize, Serialize};

use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

#[cfg(feature = "report")]
pub const CACHE: StyleKey = StyleKey::new("outcome.cache");
pub const INFO: StyleKey = StyleKey::new("outcome.info");
pub const KO: StyleKey = StyleKey::new("outcome.ko");
pub const OK: StyleKey = StyleKey::new("outcome.ok");
pub const RUN: StyleKey = StyleKey::new("outcome.run");
pub const SKIP: StyleKey = StyleKey::new("outcome.skip");
pub const WAIT: StyleKey = StyleKey::new("outcome.wait");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
	#[cfg(feature = "report")]
	Cache,
	Info,
	Ko,
	Ok,
	Run,
	Skip,
	Wait,
}

impl Outcome {
	#[must_use]
	pub const fn style(self) -> StyleKey {
		match self {
			#[cfg(feature = "report")]
			Self::Cache => CACHE,
			Self::Info => INFO,
			Self::Ko => KO,
			Self::Ok => OK,
			Self::Run => RUN,
			Self::Skip => SKIP,
			Self::Wait => WAIT,
		}
	}
}

impl Leaf for Outcome {
	const PATH: &'static str = "outcome";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::Mark {
			style: self.style(),
		}]
	}
}

#[cfg(feature = "report")]
#[must_use]
pub fn cache() -> Fragment {
	Fragment::from(Outcome::Cache)
}

#[must_use]
pub fn ok() -> Fragment {
	Fragment::from(Outcome::Ok)
}

#[must_use]
pub fn ko() -> Fragment {
	Fragment::from(Outcome::Ko)
}

#[must_use]
pub fn skip() -> Fragment {
	Fragment::from(Outcome::Skip)
}

#[must_use]
pub fn info() -> Fragment {
	Fragment::from(Outcome::Info)
}

#[must_use]
pub fn run() -> Fragment {
	Fragment::from(Outcome::Run)
}

#[must_use]
pub fn wait() -> Fragment {
	Fragment::from(Outcome::Wait)
}
