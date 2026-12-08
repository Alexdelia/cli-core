use std::fmt::{self, Debug, Formatter};
#[cfg(not(feature = "config"))]
use std::marker::PhantomData;

#[cfg(feature = "config")]
use config::{ConfigView, EmptyView};

pub struct Mount<'mount> {
	#[cfg(feature = "config")]
	pub config: &'mount dyn ConfigView,
	#[cfg(not(feature = "config"))]
	pub marker: PhantomData<&'mount ()>,
}

impl Mount<'_> {
	pub const DEFAULT: Self = Self {
		#[cfg(feature = "config")]
		config: &EmptyView,
		#[cfg(not(feature = "config"))]
		marker: PhantomData,
	};
}

impl Debug for Mount<'_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("Mount").finish_non_exhaustive()
	}
}
