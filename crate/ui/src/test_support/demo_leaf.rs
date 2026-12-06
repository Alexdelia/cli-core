use serde::Serialize;

use crate::{FragmentFlag, Leaf, Span, StyleKey};

pub(crate) const STATE_IDLE: StyleKey = StyleKey::new("demo_state.idle");
pub(crate) const ICON: StyleKey = StyleKey::new("demo.icon");
pub(crate) const MISSING: StyleKey = StyleKey::new("demo.missing");
pub(crate) const NAME: StyleKey = StyleKey::new("demo.name");
pub(crate) const SECRET: StyleKey = StyleKey::new("demo.secret");
pub(crate) const STATE_OK: StyleKey = StyleKey::new("demo_state.ok");
pub(crate) const STATE_READY: StyleKey = StyleKey::new("demo_state.ready");

#[derive(Debug, Serialize)]
pub(crate) struct DemoLeaf {
	name: &'static str,
}

impl DemoLeaf {
	pub(crate) const fn new(name: &'static str) -> Self {
		Self { name }
	}
}

impl Leaf for DemoLeaf {
	const PATH: &'static str = "demo";

	fn span_list(&self) -> Vec<Span> {
		vec![
			Span::Prefix { style: ICON },
			Span::Text {
				style: NAME,
				text: self.name.to_owned(),
			},
		]
	}
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum DemoState {
	Idle,
	Ok,
	Ready,
}

impl Leaf for DemoState {
	const PATH: &'static str = "demo_state";

	fn span_list(&self) -> Vec<Span> {
		let style = match *self {
			Self::Idle => STATE_IDLE,
			Self::Ok => STATE_OK,
			Self::Ready => STATE_READY,
		};
		vec![Span::Mark { style }]
	}
}

#[derive(Debug, Serialize)]
pub(crate) struct DemoSecret(&'static str);

impl DemoSecret {
	pub(crate) const fn new(secret: &'static str) -> Self {
		Self(secret)
	}
}

impl Leaf for DemoSecret {
	const PATH: &'static str = "demo_secret";

	fn flag(&self) -> FragmentFlag {
		FragmentFlag::Secret
	}

	fn span_list(&self) -> Vec<Span> {
		vec![Span::Text {
			style: SECRET,
			text: self.0.to_owned(),
		}]
	}
}

#[derive(Debug, Serialize)]
pub(crate) struct DemoMissing;

impl Leaf for DemoMissing {
	const PATH: &'static str = "demo_missing";

	fn span_list(&self) -> Vec<Span> {
		vec![
			Span::Prefix { style: MISSING },
			Span::Mark { style: MISSING },
			Span::Text {
				style: MISSING,
				text: " text".to_owned(),
			},
		]
	}
}

#[derive(Debug, Serialize)]
pub(crate) struct DemoSpan {
	#[serde(skip)]
	flag: FragmentFlag,
	#[serde(skip)]
	span_list: Vec<Span>,
	value: &'static str,
}

impl DemoSpan {
	pub(crate) const fn new(flag: FragmentFlag, span_list: Vec<Span>, value: &'static str) -> Self {
		Self {
			flag,
			span_list,
			value,
		}
	}
}

impl Leaf for DemoSpan {
	const PATH: &'static str = "demo_span";

	fn flag(&self) -> FragmentFlag {
		self.flag
	}

	fn span_list(&self) -> Vec<Span> {
		self.span_list.clone()
	}
}
