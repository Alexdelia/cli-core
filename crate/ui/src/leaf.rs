use serde::Serialize;

use crate::fragment_flag::FragmentFlag;
use crate::span::Span;

pub trait Leaf: Serialize {
	const PATH: &'static str;

	fn flag(&self) -> FragmentFlag {
		FragmentFlag::None
	}

	fn span_list(&self) -> Vec<Span>;
}
